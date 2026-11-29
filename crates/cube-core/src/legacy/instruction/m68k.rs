//! Motorola original MC68000 decode adapter.
use super::{Decoded, Index, Operand, Status};
use m68000::{
    addressing_modes::AddressingMode as Ea,
    instruction::{Direction, Instruction, Operands, Size},
    isa::Isa,
    memory_access::MemoryAccess,
};

fn d(n: u8) -> Operand {
    Operand::register(format!("D{n}"))
}
fn a(n: u8) -> Operand {
    Operand::register(format!("A{n}"))
}

fn bits(size: Size) -> u8 {
    size as u8 * 8
}

fn indirect(mode: &'static str, register: u8) -> Operand {
    Operand::Memory {
        mode,
        address: None,
        base: Some(format!("A{register}")),
        displacement: None,
        index: None,
    }
}

fn indexed(raw: u16) -> Option<Index> {
    (raw & 0x0700 == 0).then(|| {
        let bank = if raw & 0x8000 == 0 { 'D' } else { 'A' };
        let number = (raw >> 12) & 7;
        Index {
            register: format!("{bank}{number}"),
            bits: if raw & 0x0800 == 0 { 16 } else { 32 },
        }
    })
}

fn memory(base: String, address: Option<u32>, displacement: i32, index: Option<Index>) -> Operand {
    Operand::Memory {
        mode: if index.is_some() {
            "indexed"
        } else {
            "displacement"
        },
        address,
        base: Some(base),
        displacement: Some(displacement),
        index,
    }
}

fn ea(mode: Ea, size: Size, pc: u32) -> Option<Operand> {
    Some(match mode {
        Ea::Drd(reg) => d(reg),
        Ea::Ard(reg) => a(reg),
        Ea::Ari(reg) => indirect("indirect", reg),
        Ea::Ariwpo(reg) => indirect("postincrement", reg),
        Ea::Ariwpr(reg) => indirect("predecrement", reg),
        Ea::Ariwd(reg, disp) => memory(format!("A{reg}"), None, i32::from(disp), None),
        Ea::Ariwi8(reg, ext) => memory(
            format!("A{reg}"),
            None,
            i32::from(ext.disp()),
            Some(indexed(ext.0)?),
        ),
        Ea::AbsShort(addr) => {
            Operand::address("absolute_short", i32::from(addr as i16) as u32, None)
        }
        Ea::AbsLong(addr) => Operand::address("absolute_long", addr, None),
        Ea::Pciwd(base, disp) => memory(
            "PC".into(),
            Some(pc.wrapping_add(base).wrapping_add_signed(i32::from(disp))),
            i32::from(disp),
            None,
        ),
        Ea::Pciwi8(base, ext) => memory(
            "PC".into(),
            Some(
                pc.wrapping_add(base)
                    .wrapping_add_signed(i32::from(ext.disp())),
            ),
            i32::from(ext.disp()),
            Some(indexed(ext.0)?),
        ),
        Ea::Immediate(value) => Operand::immediate(
            if size == Size::Byte {
                value & 255
            } else {
                value
            },
            bits(size),
        ),
    })
}

fn branch(pc: u32, disp: i16) -> Operand {
    Operand::Relative {
        displacement: i32::from(disp),
        target: pc.wrapping_add(2).wrapping_add_signed(i32::from(disp)),
    }
}

fn operands(op: Instruction, pc: u32) -> Option<Vec<Operand>> {
    use Operands::*;
    let mode = |operand, size| ea(operand, size, pc);
    let word = |operand| mode(operand, Size::Word);
    let name = Isa::from(op.opcode);
    Some(match op.operands {
        NoOperands => vec![],
        Immediate(value) => {
            let mut values = vec![Operand::immediate(
                value,
                if op.opcode & 0x00ff == 0x3c { 8 } else { 16 },
            )];
            match op.opcode {
                0x003c | 0x023c | 0x0a3c => values.push(Operand::register("CCR")),
                0x007c | 0x027c | 0x0a7c => values.push(Operand::register("SR")),
                _ => {}
            }
            values
        }
        SizeEffectiveAddressImmediate(size, address, value) => vec![
            Operand::immediate(
                if size == Size::Byte {
                    value & 255
                } else {
                    value
                },
                bits(size),
            ),
            mode(address, size)?,
        ],
        EffectiveAddressCount(address, count) => vec![Operand::immediate(count, 8), word(address)?],
        EffectiveAddress(address) => match op.opcode & 0xffc0 {
            0x40c0 => vec![Operand::register("SR"), word(address)?],
            0x44c0 => vec![word(address)?, Operand::register("CCR")],
            0x46c0 => vec![word(address)?, Operand::register("SR")],
            _ => vec![word(address)?],
        },
        SizeEffectiveAddress(size, address) => vec![mode(address, size)?],
        RegisterEffectiveAddress(reg, address) => {
            let operand = word(address)?;
            match name {
                Isa::Lea => vec![operand, a(reg)],
                Isa::Bchg | Isa::Bclr | Isa::Bset | Isa::Btst => vec![d(reg), operand],
                _ => vec![operand, d(reg)],
            }
        }
        RegisterDirectionSizeRegisterDisplacement(reg, direction, _size, address, disp) => {
            let mem = memory(format!("A{address}"), None, i32::from(disp), None);
            match direction {
                Direction::RegisterToMemory => vec![d(reg), mem],
                _ => vec![mem, d(reg)],
            }
        }
        SizeRegisterEffectiveAddress(size, reg, address) => vec![mode(address, size)?, a(reg)],
        SizeEffectiveAddressEffectiveAddress(size, source, target) => {
            vec![mode(source, size)?, mode(target, size)?]
        }
        RegisterOpmodeRegister(src, direction, dst) => match direction {
            Direction::ExchangeAddress => vec![a(src), a(dst)],
            Direction::ExchangeDataAddress => vec![d(src), a(dst)],
            _ => vec![d(src), d(dst)],
        },
        OpmodeRegister(_, reg) | Register(reg) => {
            vec![if name == Isa::Unlk { a(reg) } else { d(reg) }]
        }
        Vector(vector) => vec![Operand::immediate(vector, 4)],
        RegisterDisplacement(reg, disp) => vec![a(reg), Operand::immediate(disp, 16)],
        DirectionRegister(direction, reg) => {
            let usp = Operand::register("USP");
            match direction {
                Direction::UspToRegister => vec![usp, a(reg)],
                _ => vec![a(reg), usp],
            }
        }
        DirectionSizeEffectiveAddressList(direction, size, address, mask) => {
            let list = Operand::RegisterMask {
                value: mask,
                reversed: matches!(address, Ea::Ariwpr(_)),
            };
            match direction {
                Direction::RegisterToMemory => vec![list, mode(address, size)?],
                _ => vec![mode(address, size)?, list],
            }
        }
        DataSizeEffectiveAddress(value, size, address) => {
            vec![Operand::immediate(value, 4), mode(address, size)?]
        }
        ConditionEffectiveAddress(_, address) => vec![word(address)?],
        ConditionRegisterDisplacement(_, reg, disp) => vec![d(reg), branch(pc, disp)],
        Displacement(disp) | ConditionDisplacement(_, disp) => vec![branch(pc, disp)],
        RegisterData(reg, value) => vec![Operand::immediate(value, 8), d(reg)],
        RegisterDirectionSizeEffectiveAddress(reg, direction, size, address) => {
            let addr = mode(address, size)?;
            match direction {
                Direction::DstEa => vec![d(reg), addr],
                _ => vec![addr, d(reg)],
            }
        }
        RegisterSizeEffectiveAddress(reg, size, address) => vec![mode(address, size)?, a(reg)],
        RegisterSizeModeRegister(src, _size, direction, dst) => match direction {
            Direction::MemoryToMemory => {
                vec![indirect("predecrement", src), indirect("predecrement", dst)]
            }
            _ => vec![d(src), d(dst)],
        },
        RegisterSizeRegister(src, _, dst) => vec![
            indirect("postincrement", src),
            indirect("postincrement", dst),
        ],
        DirectionEffectiveAddress(_, address) => vec![word(address)?],
        RotationDirectionSizeModeRegister(count, _, _, in_register, dst) => vec![
            if in_register {
                d(count)
            } else {
                Operand::immediate(count, 4)
            },
            d(dst),
        ],
    })
}

pub(super) fn decode(data: &[u8], pc: u32) -> Decoded {
    let Some(first) = data.first_chunk::<2>() else {
        return (1, Status::Truncated, None, Vec::new());
    };
    let code = u16::from_be_bytes(*first);
    if matches!(Isa::from(code), Isa::Unknown | Isa::Rom)
        || matches!(code,0x4e74 | 0x4e7a | 0x4e7b | 0x4848..=0x484f | 0x42c0..=0x42ff)
    {
        return (2, Status::Invalid, None, Vec::new());
    }
    // Fixed staging prevents the decoder from requesting words outside the bounded buffer.
    let mut padded = [0; 10];
    let copied = data.len().min(padded.len());
    padded[..copied].copy_from_slice(&data[..copied]);
    let mut bytes = padded.as_slice();
    let mut iter = bytes.iter_u16(0);
    let decoded = Instruction::from_memory(&mut iter).expect("aligned bounded word source");
    let length = iter.next_addr as usize;
    if length > data.len() {
        return (data.len(), Status::Truncated, None, Vec::new());
    }
    let Some(operands) = operands(decoded, pc) else {
        return (2, Status::Invalid, None, Vec::new());
    };
    let rendered = decoded.disassemble();
    let mnemonic = rendered
        .split([' ', '.'])
        .next()
        .expect("instruction mnemonic")
        .to_ascii_uppercase();
    (length, Status::Decoded, Some(mnemonic), operands)
}
