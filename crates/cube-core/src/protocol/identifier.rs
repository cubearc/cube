//! Canonical RFC 9562 UUID and Crockford ULID representations.
use super::{Result, invalid, limit};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    Ncs,
    Rfc9562,
    Microsoft,
    Future,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Uuid {
    pub text: String,
    pub bytes: [u8; 16],
    pub version: u8,
    pub variant: Variant,
}

/// Format UUID bytes in network order and report the raw version and variant.
pub fn format_uuid(bytes: [u8; 16]) -> Uuid {
    let raw = hex::encode(bytes);
    let text = [
        &raw[..8],
        &raw[8..12],
        &raw[12..16],
        &raw[16..20],
        &raw[20..],
    ]
    .join("-");
    let variant = match bytes[8] >> 5 {
        0..=3 => Variant::Ncs,
        4..=5 => Variant::Rfc9562,
        6 => Variant::Microsoft,
        _ => Variant::Future,
    };
    Uuid {
        text,
        bytes,
        version: bytes[6] >> 4,
        variant,
    }
}

/// Parse only the canonical hyphen layout, accepting either ASCII hex case.
pub fn parse_uuid(input: &str) -> Result<Uuid> {
    limit(input.len(), 128)?;
    if input.len() != 36 {
        return Err(invalid(input.len(), "UUID requires 36 bytes"));
    }
    let mut digits = [0u8; 32];
    let mut count = 0;
    for (offset, byte) in input.bytes().enumerate() {
        if matches!(offset, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Err(invalid(offset, "missing UUID hyphen"));
            }
        } else {
            if !byte.is_ascii_hexdigit() {
                return Err(invalid(offset, "invalid UUID hex digit"));
            }
            digits[count] = byte;
            count += 1;
        }
    }
    let mut bytes = [0; 16];
    hex::decode_to_slice(digits, &mut bytes).expect("32 validated ASCII hex digits");
    Ok(format_uuid(bytes))
}

const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

#[derive(Debug, Serialize, JsonSchema)]
pub struct Ulid {
    pub text: String,
    pub bytes: [u8; 16],
    pub timestamp_ms: u64,
    pub randomness: [u8; 10],
}

/// Format the 48-bit timestamp and 80-bit randomness from network-order bytes.
pub fn format_ulid(bytes: [u8; 16]) -> Ulid {
    let value = u128::from_be_bytes(bytes);
    let text = (0..26)
        .rev()
        .map(|index| CROCKFORD[((value >> (index * 5)) & 31) as usize] as char)
        .collect();
    Ulid {
        text,
        bytes,
        timestamp_ms: (value >> 80) as u64,
        randomness: bytes[6..].try_into().expect("ULID randomness is 10 bytes"),
    }
}

/// Parse 26 case-insensitive Crockford digits without aliases.
pub fn parse_ulid(input: &str) -> Result<Ulid> {
    limit(input.len(), 128)?;
    if input.len() != 26 {
        return Err(invalid(input.len(), "ULID requires 26 bytes"));
    }
    let mut value = 0u128;
    for (index, byte) in input.bytes().enumerate() {
        let digit = CROCKFORD
            .iter()
            .position(|&digit| digit == byte.to_ascii_uppercase())
            .ok_or_else(|| invalid(index, "invalid ULID digit"))?;
        if index == 0 && digit > 7 {
            return Err(invalid(0, "ULID exceeds 128 bits"));
        }
        value = (value << 5) | digit as u128;
    }
    Ok(format_ulid(value.to_be_bytes()))
}
