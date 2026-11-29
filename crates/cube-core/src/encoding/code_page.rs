//! Reversible OEM US and EBCDIC US/Canada byte-to-scalar profiles.
use crate::errors::{ErrorCode, OperationError};
use schemars::JsonSchema;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

mod code_pages;
use code_pages::{CP037, CP437};

const MAX_INPUT: usize = 1 << 20;

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Cp437,
    Cp037,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
}

impl Profile {
    fn table(self) -> &'static [u16; 256] {
        match self {
            Self::Cp437 => &CP437,
            Self::Cp037 => &CP037,
        }
    }

    fn reverse(self) -> &'static BTreeMap<char, u8> {
        static OEM: OnceLock<BTreeMap<char, u8>> = OnceLock::new();
        static EBCDIC: OnceLock<BTreeMap<char, u8>> = OnceLock::new();
        let cache = match self {
            Self::Cp437 => &OEM,
            Self::Cp037 => &EBCDIC,
        };
        cache.get_or_init(|| {
            let reverse: BTreeMap<_, _> = self
                .table()
                .iter()
                .enumerate()
                .map(|(index, &value)| (scalar(value), index as u8))
                .collect();
            assert_eq!(reverse.len(), 256, "pinned mapping must be bijective");
            reverse
        })
    }
}

fn scalar(value: u16) -> char {
    char::from_u32(u32::from(value)).expect("pinned mapping contains valid scalars")
}

fn bound(length: usize) -> Result<(), OperationError> {
    if length > MAX_INPUT {
        return Err(OperationError::new(
            ErrorCode::ResourceLimit,
            "code-page input exceeds 1 MiB",
        ));
    }
    Ok(())
}

/// Decode the exact mapped scalars, including the control code points.
pub fn decode(input: &[u8], profile: Profile) -> Result<String, OperationError> {
    bound(input.len())?;
    let table = profile.table();
    Ok(input
        .iter()
        .map(|item| scalar(table[usize::from(*item)]))
        .collect())
}

/// Encode exact Unicode scalars with the selected page's inverse mapping.
pub fn encode(text: &str, profile: Profile) -> Result<Vec<u8>, OperationError> {
    bound(text.len())?;
    let reverse = profile.reverse();
    text.char_indices()
        .map(|(offset, glyph)| {
            reverse.get(&glyph).copied().ok_or_else(|| {
                OperationError::new(
                    ErrorCode::InvalidInput,
                    "scalar has no exact code-page mapping",
                )
                .offset(offset as u64)
            })
        })
        .collect()
}
