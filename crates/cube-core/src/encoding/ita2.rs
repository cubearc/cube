//! Shared ITU-T S.1 (03/93) international five-bit decoder and shift evidence.
use crate::errors::{ErrorCode, OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const LETTERS: [char; 32] = [
    '\0', 'E', '\n', 'A', ' ', 'S', 'I', 'U', '\r', 'D', 'R', 'J', 'N', 'F', 'C', 'K', 'T', 'Z',
    'L', 'W', 'H', 'Y', 'P', 'Q', 'O', 'B', 'G', '\0', 'M', 'X', 'V', '\0',
];
const FIGURES: [char; 32] = [
    '\0', '3', '\n', '-', ' ', '\'', '8', '7', '\r', '\0', '4', '\0', ',', '\0', ':', '(', '5',
    '+', ')', '2', '\0', '6', '0', '1', '9', '?', '\0', '\0', '.', '/', '=', '\0',
];

#[derive(Clone, Copy, Default, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shift {
    #[default]
    Letters,
    Figures,
    Unknown,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Letters,
    Figures,
    Null,
    WhoAreYou,
    Bell,
    Unassigned,
    Uncertain,
}

#[derive(Serialize, JsonSchema)]
pub struct Unit {
    pub code: Option<u8>,
    pub kind: Kind,
    pub character: Option<char>,
    pub shift: Shift,
}

#[derive(Serialize, JsonSchema)]
pub struct Decoded {
    pub text: String,
    pub final_shift: Shift,
    pub units: Vec<Unit>,
}

fn interpret(code: u8, shift: Shift) -> (Kind, Option<char>, Shift) {
    match (code, shift) {
        (0, _) => (Kind::Null, None, shift),
        (27, _) => (Kind::Figures, None, Shift::Figures),
        (31, _) => (Kind::Letters, None, Shift::Letters),
        (2 | 4 | 8, _) => (Kind::Text, Some(LETTERS[usize::from(code)]), shift),
        (_, Shift::Unknown) => (Kind::Uncertain, None, shift),
        (9, Shift::Figures) => (Kind::WhoAreYou, None, shift),
        (11, Shift::Figures) => (Kind::Bell, None, shift),
        (13 | 20 | 26, Shift::Figures) => (Kind::Unassigned, None, shift),
        (_, Shift::Figures) => (Kind::Text, Some(FIGURES[usize::from(code)]), shift),
        (_, Shift::Letters) => (Kind::Text, Some(LETTERS[usize::from(code)]), shift),
    }
}

/// Decode exact code units. An unknown unit suspends interpretation until a shift arrives.
pub fn decode(codes: &[Option<u8>], mut shift: Shift) -> Result<Decoded, OperationError> {
    if codes.len() > 65_536 {
        return Err(OperationError::new(
            ErrorCode::ResourceLimit,
            "ITA2 exceeds 65536 units",
        ));
    }
    if codes.iter().flatten().any(|code| *code > 31) {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "ITA2 units must be in 0..=31",
        ));
    }
    let mut units = Vec::with_capacity(codes.len());
    let mut text = String::new();
    for &code in codes {
        let (kind, character, next) = code
            .map_or((Kind::Uncertain, None, Shift::Unknown), |code| {
                interpret(code, shift)
            });
        if let Some(c) = character {
            text.push(c);
        }
        shift = next;
        units.push(Unit {
            code,
            kind,
            character,
            shift,
        });
    }
    Ok(Decoded {
        text,
        final_shift: shift,
        units,
    })
}
