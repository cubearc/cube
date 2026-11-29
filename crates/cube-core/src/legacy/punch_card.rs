//! IBM 29 Model E alphanumeric and numeric punched-card columns.
use super::layout::{invalid, resource};
use crate::errors::{ErrorCode, OperationError};
use schemars::JsonSchema;
use serde::Deserialize;

const MAX_CARDS: usize = 10000;
const MAX_COLUMNS: usize = 800000;
const ROWS: [u8; 12] = [12, 11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    #[serde(rename = "ibm_029")]
    Ibm029,
    HollerithNumeric,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
    #[serde(default)]
    pub standard_width: bool,
    #[serde(default)]
    pub pad_spaces: bool,
}

const fn row(n: u8) -> u16 {
    match n {
        12 => 0x800,
        11 => 0x400,
        _ => 0x200 >> n,
    }
}

const fn punches(ch: char, profile: Profile) -> Option<u16> {
    match ch {
        ' ' => return Some(0),
        '0'..='9' => return Some(row(ch as u8 - b'0')),
        _ => {}
    }
    if matches!(profile, Profile::HollerithNumeric) {
        return None;
    }
    Some(match ch {
        'A'..='I' => row(12) | row(ch as u8 - b'A' + 1),
        'J'..='R' => row(11) | row(ch as u8 - b'J' + 1),
        'S'..='Z' => row(0) | row(ch as u8 - b'S' + 2),
        '&' => row(12),
        '-' => row(11),
        '/' => row(0) | row(1),
        '¢' => row(12) | row(2) | row(8),
        '.' => row(12) | row(3) | row(8),
        '<' => row(12) | row(4) | row(8),
        '(' => row(12) | row(5) | row(8),
        '+' => row(12) | row(6) | row(8),
        '|' => row(12) | row(7) | row(8),
        '!' => row(11) | row(2) | row(8),
        '$' => row(11) | row(3) | row(8),
        '*' => row(11) | row(4) | row(8),
        ')' => row(11) | row(5) | row(8),
        ';' => row(11) | row(6) | row(8),
        '¬' => row(11) | row(7) | row(8),
        ',' => row(0) | row(3) | row(8),
        '%' => row(0) | row(4) | row(8),
        '_' => row(0) | row(5) | row(8),
        '>' => row(0) | row(6) | row(8),
        '?' => row(0) | row(7) | row(8),
        ':' => row(2) | row(8),
        '#' => row(3) | row(8),
        '@' => row(4) | row(8),
        '\'' => row(5) | row(8),
        '=' => row(6) | row(8),
        '"' => row(7) | row(8),
        _ => return None,
    })
}

fn lengths(
    count: usize,
    widths: impl Iterator<Item = usize>,
    options: &Options,
    encode: bool,
) -> Result<(), OperationError> {
    if count > MAX_CARDS {
        return Err(resource("request exceeds 10000 punch cards"));
    }
    if options.pad_spaces && (!options.standard_width || !encode) {
        return Err(OperationError::new(
            ErrorCode::InvalidParameter,
            "padding requires standard-width card encoding",
        ));
    }
    let mut total = 0;
    for (index, width) in widths.enumerate() {
        if options.standard_width && width != 80 && (!options.pad_spaces || width > 80) {
            return Err(invalid(index, "standard card requires exactly 80 columns"));
        }
        total += if options.standard_width { 80 } else { width };
        if total > MAX_COLUMNS {
            return Err(resource("request exceeds 800000 punched columns"));
        }
    }
    Ok(())
}

/// The binary mask order, from the most to the least significant bit.
pub const fn rows() -> [u8; 12] {
    ROWS
}

/// Encode each input card independently, with optional explicit space padding.
pub fn encode(cards: &[String], options: Options) -> Result<Vec<Vec<u16>>, OperationError> {
    lengths(
        cards.len(),
        cards.iter().map(|card| card.chars().count()),
        &options,
        true,
    )?;
    let mut offset = 0;
    cards
        .iter()
        .map(|card| {
            let mut result = Vec::new();
            for ch in card.chars() {
                result.push(punches(ch, options.profile).ok_or_else(|| {
                    invalid(offset, "unrepresentable character in punch-card profile")
                })?);
                offset += 1;
            }
            if options.pad_spaces {
                result.resize(80, 0);
            }
            Ok(result)
        })
        .collect()
}

/// Decode canonical masks and reject unassigned patterns or masks wider than twelve bits.
pub fn decode(cards: &[Vec<u16>], options: Options) -> Result<Vec<String>, OperationError> {
    lengths(cards.len(), cards.iter().map(Vec::len), &options, false)?;
    let mut inverse = [None; 4096];
    for ch in (' '..='~').chain(['¢', '¬']) {
        if let Some(mask) = punches(ch, options.profile) {
            inverse[usize::from(mask)] = Some(ch);
        }
    }
    let mut offset = 0;
    cards
        .iter()
        .map(|card| {
            card.iter()
                .map(|&mask| {
                    let ch = inverse
                        .get(usize::from(mask))
                        .copied()
                        .flatten()
                        .ok_or_else(|| invalid(offset, "unassigned 12-bit punch pattern"))?;
                    offset += 1;
                    Ok(ch)
                })
                .collect()
        })
        .collect()
}
