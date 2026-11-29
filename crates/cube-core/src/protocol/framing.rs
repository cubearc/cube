//! RFC 1055 SLIP and original consistent overhead byte stuffing (COBS).
use super::{MIB, Result, invalid, limit};
use schemars::JsonSchema;
use serde::Deserialize;

const END: u8 = 0xc0;
const ESC: u8 = 0xdb;

/// SLIP delimiter policy. A present leading delimiter is explicitly consumed.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlipOptions {
    #[serde(default)]
    pub leading_end: bool,
    #[serde(default = "trailing_end")]
    pub trailing_end: bool,
}

const fn trailing_end() -> bool {
    true
}

/// RFC 1055 substitutions with an explicitly selected leading and trailing END.
pub fn slip_encode(input: &[u8], leading: bool, trailing: bool) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    let length = input.len()
        + input
            .iter()
            .filter(|&&byte| matches!(byte, END | ESC))
            .count()
        + usize::from(leading)
        + usize::from(trailing);
    limit(length, 2 * MIB)?;
    let mut encoded = Vec::with_capacity(length);
    if leading {
        encoded.push(END);
    }
    for &byte in input {
        match byte {
            END => encoded.extend_from_slice(&[ESC, 0xdc]),
            ESC => encoded.extend_from_slice(&[ESC, 0xdd]),
            _ => encoded.push(byte),
        }
    }
    if trailing {
        encoded.push(END);
    }
    Ok(encoded)
}

/// Decode the first frame and return its exact consumed byte count.
pub fn slip_decode(input: &[u8], leading: bool, trailing: bool) -> Result<(Vec<u8>, usize)> {
    limit(input.len(), 2 * MIB)?;
    let mut offset = usize::from(leading);
    if leading && input.first() != Some(&END) {
        return Err(invalid(0, "missing leading SLIP END"));
    }
    let mut payload = Vec::new();
    while let Some(&byte) = input.get(offset) {
        offset += 1;
        let value = match byte {
            END if trailing => return Ok((payload, offset)),
            END => return Err(invalid(offset - 1, "unexpected SLIP END")),
            ESC => {
                let value = match input.get(offset) {
                    Some(0xdc) => END,
                    Some(0xdd) => ESC,
                    _ => return Err(invalid(offset - 1, "invalid or truncated SLIP escape")),
                };
                offset += 1;
                value
            }
            value => value,
        };
        limit(payload.len() + 1, MIB)?;
        payload.push(value);
    }
    if trailing {
        return Err(invalid(offset, "missing trailing SLIP END"));
    }
    Ok((payload, offset))
}

/// Explicit zero delimiter for a complete COBS record.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CobsOptions {
    #[serde(default)]
    pub delimited: bool,
}

/// Encode original COBS and optionally append a zero delimiter.
pub fn cobs_encode(input: &[u8], delimited: bool) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    let mut encoded = Vec::with_capacity(input.len() + input.len() / 254 + 2);
    let mut segments = input.split(|byte| *byte == 0).peekable();
    while let Some(segment) = segments.next() {
        let (blocks, remainder) = segment.as_chunks::<254>();
        for block in blocks {
            encoded.push(255);
            encoded.extend_from_slice(block);
        }
        if !remainder.is_empty() || segment.is_empty() || segments.peek().is_some() {
            encoded.push((remainder.len() + 1) as u8);
            encoded.extend_from_slice(remainder);
        }
    }
    if delimited {
        encoded.push(0);
    }
    Ok(encoded)
}

/// Decode one original COBS record, including the selected delimiter if present.
pub fn cobs_decode(input: &[u8], delimited: bool) -> Result<Vec<u8>> {
    limit(input.len(), 2 * MIB)?;
    let frame = if delimited {
        input
            .strip_suffix(&[0])
            .ok_or_else(|| invalid(input.len(), "missing COBS delimiter"))?
    } else {
        input
    };
    if frame.is_empty() {
        return Err(invalid(0, "missing COBS code"));
    }
    let mut decoded = Vec::new();
    let mut offset = 0;
    while offset < frame.len() {
        let code = frame[offset] as usize;
        if code == 0 {
            return Err(invalid(offset, "invalid zero COBS code"));
        }
        let end = offset + code;
        let block = frame
            .get(offset + 1..end)
            .ok_or_else(|| invalid(offset, "truncated COBS block"))?;
        if let Some(zero) = block.iter().position(|&byte| byte == 0) {
            return Err(invalid(offset + 1 + zero, "zero byte in COBS block"));
        }
        let separator = end < frame.len() && code != 255;
        limit(decoded.len() + block.len() + usize::from(separator), MIB)?;
        decoded.extend_from_slice(block);
        if separator {
            decoded.push(0);
        }
        offset = end;
    }
    Ok(decoded)
}
