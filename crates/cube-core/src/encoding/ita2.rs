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
use crate::binary::{
    bit_units::{self, Pack, Tail, Unpack},
    packing::BitOrder,
};

const MAX_UNITS: usize = 65_536;

#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InitialShift {
    #[default]
    Letters,
    Figures,
}

impl From<InitialShift> for Shift {
    fn from(start: InitialShift) -> Self {
        match start {
            InitialShift::Letters => Self::Letters,
            InitialShift::Figures => Self::Figures,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EncodeOptions {
    #[serde(default)]
    pub initial_shift: InitialShift,
    pub bit_order: Option<BitOrder>,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Packing {
    pub bit_order: BitOrder,
    #[schemars(range(max = 327680))]
    pub valid_bits: usize,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DecodeOptions {
    #[serde(default)]
    pub initial_shift: InitialShift,
    pub packing: Option<Packing>,
}

#[derive(Serialize, JsonSchema)]
pub struct TapeReport {
    pub text: String,
    pub initial_shift: Shift,
    pub final_shift: Shift,
    /// One letter per code, with T/L/F/Z/W/B/U for text and control kinds.
    pub evidence: String,
}

fn check_length(length: usize) -> Result<(), OperationError> {
    if length > MAX_UNITS {
        return Err(OperationError::new(
            ErrorCode::ResourceLimit,
            "ITA2 exceeds 65536 units",
        ));
    }
    Ok(())
}

/// Decode an exact tape with explicit starting state and one evidence mark per unit.
pub fn read_tape(codes: &[u8], initial: InitialShift) -> Result<TapeReport, OperationError> {
    check_length(codes.len())?;
    let mut shift = Shift::from(initial);
    let mut text = String::new();
    let mut evidence = String::with_capacity(codes.len());
    for (index, &code) in codes.iter().enumerate() {
        if code > 31 {
            return Err(OperationError::new(
                ErrorCode::InvalidInput,
                "ITA2 values must be in 0..=31",
            )
            .offset(index as u64));
        }
        let (kind, character, next) = interpret(code, shift);
        if let Some(character) = character {
            text.push(character);
        }
        evidence.push(match kind {
            Kind::Text => 'T',
            Kind::Letters => 'L',
            Kind::Figures => 'F',
            Kind::Null => 'Z',
            Kind::WhoAreYou => 'W',
            Kind::Bell => 'B',
            Kind::Unassigned => 'U',
            Kind::Uncertain => unreachable!("explicit shift and exact codes"),
        });
        shift = next;
    }
    Ok(TapeReport {
        text,
        initial_shift: initial.into(),
        final_shift: shift,
        evidence,
    })
}

fn code_for(character: char, shift: Shift) -> Option<u8> {
    let table = match shift {
        Shift::Letters => &LETTERS,
        Shift::Figures => &FIGURES,
        Shift::Unknown => unreachable!("encoder always has a known shift"),
    };
    if character == '\0' {
        return None;
    }
    table
        .iter()
        .position(|&candidate| candidate == character)
        .map(|index| index as u8)
}

/// Encode International Table S.1 text and insert only the required shifts.
pub fn write_tape(text: &str, initial: InitialShift) -> Result<Vec<u8>, OperationError> {
    check_length(text.len())?;
    let mut shift = Shift::from(initial);
    let mut codes = Vec::with_capacity(text.len());
    for (offset, character) in text.char_indices() {
        if let Some(code) = code_for(character, shift) {
            check_length(codes.len() + 1)?;
            codes.push(code);
            continue;
        }
        let (next, shift_code) = match shift {
            Shift::Letters => (Shift::Figures, 27),
            Shift::Figures => (Shift::Letters, 31),
            Shift::Unknown => unreachable!("explicit initial shift"),
        };
        let code = code_for(character, next).ok_or_else(|| {
            OperationError::new(
                ErrorCode::InvalidInput,
                "character has no international ITA2 assignment",
            )
            .offset(offset as u64)
        })?;
        check_length(codes.len() + 2)?;
        codes.extend([shift_code, code]);
        shift = next;
    }
    Ok(codes)
}

fn unit_shift(index: usize, order: BitOrder) -> usize {
    match order {
        BitOrder::Lsb => index,
        BitOrder::Msb => 4 - index,
    }
}

/// Pack five-bit units with stable significance and zero padding at the end.
pub fn pack_tape(codes: &[u8], order: BitOrder) -> Result<(Vec<u8>, usize), OperationError> {
    check_length(codes.len())?;
    if codes.iter().any(|&code| code > 31) {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "ITA2 values must be in 0..=31",
        ));
    }
    let bits: Vec<_> = codes
        .iter()
        .flat_map(|code| (0..5).map(move |i| (code >> unit_shift(i, order)) & 1))
        .collect();
    bit_units::pack(
        &bits,
        Pack {
            bit_order: order,
            tail: Tail::PadZero,
        },
    )
}

/// Require the exact packed extent, complete units and zero padding.
pub fn unpack_tape(data: &[u8], packing: Packing) -> Result<Vec<u8>, OperationError> {
    let bits = packing.valid_bits;
    check_length(bits / 5)?;
    if !bits.is_multiple_of(5) || data.len() != bits.div_ceil(8) {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "packed ITA2 needs an exact extent and whole five-bit units",
        ));
    }
    let order = packing.bit_order;
    let (expanded, _) = bit_units::unpack(
        data,
        Unpack {
            bit_order: order,
            valid_bits: data.len() * 8,
        },
    )?;
    if expanded[bits..].iter().any(|&bit| bit != 0) {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "packed ITA2 padding must be zero",
        ));
    }
    Ok(expanded[..bits]
        .as_chunks::<5>()
        .0
        .iter()
        .map(|chunk| {
            chunk.iter().enumerate().fold(0, |value, (index, bit)| {
                value | bit << unit_shift(index, order)
            })
        })
        .collect())
}
