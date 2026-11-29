//! Deterministic game notation, grid validation, and card transformations.
use crate::{errors::OperationError, formal_work::resource};
use schemars::JsonSchema;
use serde::Deserialize;

pub mod cards;
pub mod chess;
pub mod grids;
pub mod nonogram;
pub mod pgn;
pub mod profiles;

type Result<T> = std::result::Result<T, OperationError>;
const MIB: usize = 1 << 20;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    /// Optional tighter work ceiling in the profile's documented work units.
    pub max_work: Option<usize>,
}

fn limit(value: usize, maximum: usize, message: &str) -> Result<()> {
    if value > maximum {
        return Err(resource(message));
    }
    Ok(())
}
