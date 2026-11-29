//! Read-only Atari GEMDOS 0x601A executable structure.
use super::layout::{Span, be16, be32, bound, invalid, resource, slice};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
pub struct Symbol {
    pub source: Span,
    pub name_hex: String,
    pub flags: u16,
    pub value: u32,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub text: Span,
    pub data: Span,
    pub bss_bytes: u32,
    pub symbol_table: Span,
    pub symbols: Vec<Symbol>,
    pub reserved: u32,
    pub flags: u32,
    pub absolute_flag: u16,
    pub relocation_table: Option<Span>,
    pub relocations: Vec<u32>,
}

fn relocations(data: &[u8], start: usize, initialized: usize) -> Result<Vec<u32>, OperationError> {
    let mut position = start + 4;
    let mut target = be32(data, start)?;
    if target == 0 {
        if data.len() != position {
            return Err(invalid(position, "bytes after empty TOS relocation table"));
        }
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    loop {
        if !target.is_multiple_of(2) || u64::from(target) + 4 > initialized as u64 {
            return Err(invalid(
                position - 1,
                "TOS relocation longword exceeds initialized segments",
            ));
        }
        if result.len() == 65536 {
            return Err(resource("TOS image exceeds 65536 relocations"));
        }
        result.push(target);
        loop {
            let delta = slice(data, position, 1)?[0];
            position += 1;
            match delta {
                0 if position == data.len() => return Ok(result),
                0 => return Err(invalid(position, "bytes after TOS relocation terminator")),
                1 => {
                    target += 254;
                    if u64::from(target) + 4 > initialized as u64 {
                        return Err(invalid(
                            position - 1,
                            "TOS relocation continuation exceeds initialized segments",
                        ));
                    }
                }
                _ => {
                    target += u32::from(delta);
                    break;
                }
            }
        }
    }
}

fn symbols(data: &[u8], start: usize, length: usize) -> Result<Vec<Symbol>, OperationError> {
    let (records, remainder) = slice(data, start, length)?.as_chunks::<14>();
    if !remainder.is_empty() {
        return Err(invalid(start, "expected 14-byte GEMDOS symbol records"));
    }
    // The shortest serialized symbol entry occupies 81 bytes.
    if records.len() > (4 << 20) / 81 {
        return Err(resource("GEMDOS symbol report exceeds 4 MiB"));
    }
    records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            let flags = be16(record, 8)?;
            let offset = start + index * 14;
            if flags & 0x0048 == 0x0048 {
                return Err(invalid(
                    offset + 8,
                    "extended GST symbol names are outside the DRI profile",
                ));
            }
            Ok(Symbol {
                source: Span::new(offset, 14),
                name_hex: encoding::hex_encode(&record[..8]),
                flags,
                value: be32(record, 10)?,
            })
        })
        .collect()
}

/// Validate an original GEMDOS header, DRI symbols and relocation deltas.
pub fn inspect(data: &[u8]) -> Result<Report, OperationError> {
    bound(data, 16 << 20)?;
    let header = slice(data, 0, 28)?;
    if be16(header, 0)? != 0x601a {
        return Err(invalid(0, "missing GEMDOS 601A signature"));
    }
    let text_bytes = be32(header, 2)?;
    let data_bytes = be32(header, 6)?;
    let bss_bytes = be32(header, 10)?;
    let initialized = text_bytes
        .checked_add(data_bytes)
        .and_then(|length| length.checked_add(bss_bytes).map(|_| length))
        .ok_or_else(|| invalid(2, "TOS segments overflow the address range"))?
        as usize;
    slice(data, 28, initialized)?;
    let symbol_start = 28 + initialized;
    let symbol_bytes = be32(header, 14)? as usize;
    let symbols = symbols(data, symbol_start, symbol_bytes)?;
    let reloc_start = symbol_start + symbol_bytes;
    let absolute_flag = be16(header, 26)?;
    let (relocation_table, relocations) = if absolute_flag == 0 {
        (
            Some(Span::new(reloc_start, data.len() - reloc_start)),
            relocations(data, reloc_start, initialized)?,
        )
    } else {
        if reloc_start != data.len() {
            return Err(invalid(reloc_start, "bytes after absolute TOS image"));
        }
        (None, Vec::new())
    };
    Ok(Report {
        text: Span::new(28, text_bytes as usize),
        data: Span::new(28 + text_bytes as usize, data_bytes as usize),
        bss_bytes,
        symbol_table: Span::new(symbol_start, symbol_bytes),
        symbols,
        reserved: be32(header, 18)?,
        flags: be32(header, 22)?,
        absolute_flag,
        relocation_table,
        relocations,
    })
}
