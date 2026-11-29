//! 3GPP TS 23.038 V18.0.0 default alphabet and SMS septet packing.
use super::{Result, invalid, limit, parameter};
use schemars::JsonSchema;
use serde::Deserialize;
use std::sync::LazyLock;

const BASIC: [char; 128] = [
    '@', '£', '$', '¥', 'è', 'é', 'ù', 'ì', 'ò', 'Ç', '\n', 'Ø', 'ø', '\r', 'Å', 'å', 'Δ', '_',
    'Φ', 'Γ', 'Λ', 'Ω', 'Π', 'Ψ', 'Σ', 'Θ', 'Ξ', '\u{1b}', 'Æ', 'æ', 'ß', 'É', ' ', '!', '"', '#',
    '¤', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1', '2', '3', '4', '5', '6',
    '7', '8', '9', ':', ';', '<', '=', '>', '?', '¡', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I',
    'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'Ä', 'Ö',
    'Ñ', 'Ü', '§', '¿', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
    'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'ä', 'ö', 'ñ', 'ü', 'à',
];
const EXTENSION: [(u8, char); 10] = [
    (10, '\u{c}'),
    (20, '^'),
    (40, '{'),
    (41, '}'),
    (47, '\\'),
    (60, '['),
    (61, '~'),
    (62, ']'),
    (64, '|'),
    (101, '€'),
];
const ESC: u8 = 27;
const MAX_SEPTETS: usize = 65_536;
static ENCODING: LazyLock<Vec<(char, [u8; 2])>> = LazyLock::new(|| {
    let mut table = BASIC
        .iter()
        .enumerate()
        .filter(|&(index, _)| index != usize::from(ESC))
        .map(|(index, &ch)| (ch, [index as u8, 0]))
        .chain(EXTENSION.iter().map(|&(code, ch)| (ch, [ESC, code])))
        .collect::<Vec<_>>();
    table.sort_unstable_by_key(|&(ch, _)| ch);
    table
});

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Packing {
    #[schemars(range(max = 65536))]
    pub count: usize,
    #[serde(default)]
    #[schemars(range(max = 6))]
    pub fill_bits: u8,
}

/// Encode the default and extension alphabets as unpacked septet bytes.
pub fn encode(input: &str) -> Result<Vec<u8>> {
    limit(input.len(), MAX_SEPTETS * 4)?;
    let mut septets = Vec::with_capacity(input.len().min(MAX_SEPTETS));
    for (offset, scalar) in input.char_indices() {
        let index = ENCODING
            .binary_search_by_key(&scalar, |&(ch, _)| ch)
            .map_err(|_| invalid(offset, "scalar outside GSM default and extension alphabets"))?;
        let codes = ENCODING[index].1;
        let length = if codes[0] == ESC { 2 } else { 1 };
        limit(septets.len() + length, MAX_SEPTETS)?;
        septets.extend_from_slice(&codes[..length]);
    }
    Ok(septets)
}

/// Decode unpacked septets and preserve the mapped control characters.
pub fn decode(input: &[u8]) -> Result<String> {
    limit(input.len(), MAX_SEPTETS)?;
    let mut text = String::with_capacity(input.len());
    let mut bytes = input.iter().enumerate();
    while let Some((offset, &byte)) = bytes.next() {
        let scalar = if byte == ESC {
            let (_, next) = bytes
                .next()
                .ok_or_else(|| invalid(offset, "dangling GSM escape"))?;
            EXTENSION
                .iter()
                .find(|&&(code, _)| code == *next)
                .map(|entry| entry.1)
                .ok_or_else(|| invalid(offset + 1, "unsupported GSM extension code"))?
        } else {
            *BASIC
                .get(byte as usize)
                .ok_or_else(|| invalid(offset, "GSM septet exceeds 127"))?
        };
        text.push(scalar);
    }
    Ok(text)
}

fn layout(count: usize, fill: u8) -> Result<(usize, usize)> {
    limit(count, MAX_SEPTETS)?;
    if fill > 6 {
        return Err(parameter("fill_bits", "GSM fill width exceeds six bits"));
    }
    let bits = count * 7 + usize::from(fill);
    Ok((bits, bits.div_ceil(8)))
}

/// Pack exactly the declared count of septets, least-significant bit first.
pub fn pack(input: &[u8], count: usize, fill: u8) -> Result<Vec<u8>> {
    let (_, length) = layout(count, fill)?;
    if input.len() != count {
        return Err(parameter(
            "count",
            "declared count differs from septet byte length",
        ));
    }
    let mut output = vec![0; length];
    for (index, &value) in input.iter().enumerate() {
        if value > 127 {
            return Err(invalid(index, "GSM septet exceeds 127"));
        }
        let position = usize::from(fill) + index * 7;
        let shift = position % 8;
        output[position / 8] |= value << shift;
        if shift > 1 {
            output[position / 8 + 1] |= value >> (8 - shift);
        }
    }
    Ok(output)
}

/// Unpack exactly the specified count and check zero fill and spare bits.
pub fn unpack(input: &[u8], count: usize, fill: u8) -> Result<Vec<u8>> {
    let (bits, length) = layout(count, fill)?;
    if input.len() != length {
        return Err(parameter(
            "count",
            "packed extent does not match count and fill bits",
        ));
    }
    if input
        .first()
        .is_some_and(|byte| byte & ((1 << fill) - 1) != 0)
    {
        return Err(invalid(0, "nonzero GSM fill bits"));
    }
    if bits % 8 != 0 && input[length - 1] >> (bits % 8) != 0 {
        return Err(invalid(length - 1, "nonzero GSM spare bits"));
    }
    Ok((0..count)
        .map(|index| {
            let position = usize::from(fill) + index * 7;
            let shift = position % 8;
            let low = input[position / 8] >> shift;
            let high = if shift > 1 {
                input[position / 8 + 1] << (8 - shift)
            } else {
                0
            };
            (low | high) & 127
        })
        .collect())
}
