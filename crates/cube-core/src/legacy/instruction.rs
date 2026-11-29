//! Bounded instruction evidence from decode-only entry points.
mod m68k;
use super::layout::{bound, resource};
use crate::{
    encoding,
    errors::{ErrorCode, OperationError},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    #[serde(rename = "nmos_6502")]
    Nmos6502,
    Mc68000,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
    pub origin: u32,
}

#[derive(Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Decoded,
    Invalid,
    Truncated,
}

#[derive(Serialize, JsonSchema)]
pub struct Index {
    pub register: String,
    pub bits: u8,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Operand {
    Register {
        name: String,
    },
    Immediate {
        value: i64,
        bits: u8,
    },
    Relative {
        displacement: i32,
        target: u32,
    },
    RegisterMask {
        value: u16,
        reversed: bool,
    },
    Memory {
        mode: &'static str,
        #[serde(skip_serializing_if = "Option::is_none")]
        address: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        base: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        displacement: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        index: Option<Index>,
    },
}

#[derive(Serialize, JsonSchema)]
pub struct Record {
    pub offset: u32,
    pub address: u32,
    pub length: u8,
    pub raw_hex: String,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mnemonic: Option<String>,
    pub operands: Vec<Operand>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: Profile,
    pub origin: u32,
    pub instructions: Vec<Record>,
}

type Decoded = (usize, Status, Option<String>, Vec<Operand>);

impl Operand {
    fn register(name: impl Into<String>) -> Self {
        Self::Register { name: name.into() }
    }
    fn immediate(value: impl Into<i64>, bits: u8) -> Self {
        Self::Immediate {
            value: value.into(),
            bits,
        }
    }
    fn address(mode: &'static str, address: impl Into<u32>, index: Option<Index>) -> Self {
        Self::Memory {
            mode,
            address: Some(address.into()),
            base: None,
            displacement: None,
            index,
        }
    }
}

fn nmos_6502(data: &[u8], pc: u32) -> Decoded {
    use mos6502::Operand as Nmos;
    let Some(ins) = mos6502::decode(data, pc) else {
        return (1, Status::Invalid, None, Vec::new());
    };
    let length = ins.len();
    if length > data.len() {
        return (data.len(), Status::Truncated, None, Vec::new());
    }
    let index = |register: &str| {
        Some(Index {
            register: register.into(),
            bits: 8,
        })
    };
    let operands = ins
        .operands()
        .as_slice()
        .iter()
        .filter_map(|&op| {
            Some(match op {
                Nmos::Implied => return None,
                Nmos::Accumulator => Operand::register("A"),
                Nmos::Imm8(value) => Operand::immediate(value, 8),
                Nmos::ZeroPage(value) => Operand::address("zero_page", value, None),
                Nmos::ZeroPageX(value) => Operand::address("zero_page", value, index("X")),
                Nmos::ZeroPageY(value) => Operand::address("zero_page", value, index("Y")),
                Nmos::Absolute(value) => Operand::address("absolute", value, None),
                Nmos::AbsoluteX(value) => Operand::address("absolute", value, index("X")),
                Nmos::AbsoluteY(value) => Operand::address("absolute", value, index("Y")),
                Nmos::Indirect(value) => Operand::address("indirect", value, None),
                Nmos::IndexedIndirect(value) => {
                    Operand::address("indexed_indirect", value, index("X"))
                }
                Nmos::IndirectIndexed(value) => {
                    Operand::address("indirect_indexed", value, index("Y"))
                }
                Nmos::Relative(value) => Operand::Relative {
                    displacement: i32::from(value),
                    target: u32::from(
                        (pc as u16)
                            .wrapping_add(2)
                            .wrapping_add_signed(i16::from(value)),
                    ),
                },
            })
        })
        .collect();
    (
        length,
        Status::Decoded,
        Some(ins.mnemonic().as_str().to_ascii_uppercase()),
        operands,
    )
}

#[derive(Default)]
struct Count(usize);
impl std::io::Write for Count {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Disassemble sequential records from caller-owned bytes without following branches.
pub fn decode(data: &[u8], options: Options) -> Result<Report, OperationError> {
    bound(data, 65536)?;
    if (matches!(options.profile, Profile::Nmos6502) && options.origin > 65535)
        || (matches!(options.profile, Profile::Mc68000) && !options.origin.is_multiple_of(2))
    {
        return Err(OperationError::new(
            ErrorCode::InvalidParameter,
            "origin is outside the ISA address or alignment profile",
        ));
    }
    let mut offset = 0;
    let mut instructions = Vec::new();
    let mut bytes = Count(64);
    while offset < data.len() {
        let tail = &data[offset..];
        let address = options.origin.wrapping_add(offset as u32);
        let address = match options.profile {
            Profile::Nmos6502 => address & 65535,
            Profile::Mc68000 => address,
        };
        let (length, status, mnemonic, operands) = match options.profile {
            Profile::Nmos6502 => nmos_6502(tail, address),
            Profile::Mc68000 => m68k::decode(tail, address),
        };
        let record = Record {
            offset: offset as u32,
            address,
            length: length as u8,
            raw_hex: encoding::hex_encode(&tail[..length]),
            status,
            mnemonic,
            operands,
        };
        serde_json::to_writer(&mut bytes, &record).expect("counting writer cannot fail");
        bytes.0 += 1;
        if bytes.0 > 4 << 20 {
            return Err(resource("instruction report exceeds 4 MiB"));
        }
        instructions.push(record);
        offset += length;
    }
    Ok(Report {
        profile: options.profile,
        origin: options.origin,
        instructions,
    })
}
