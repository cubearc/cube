//! Typed game ports over Core-owned algorithms.
use super::field;
use crate::{
    errors::{ErrorCode, OperationError},
    games::{self, cards, chess, grids, nonogram, pgn, profiles},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

pub(super) fn supports(operation: &str) -> bool {
    profiles::OPERATIONS
        .iter()
        .any(|entry| entry.id == operation)
}

fn options<T: DeserializeOwned>(parameters: Value) -> Result<T, OperationError> {
    serde_json::from_value(parameters).map_err(|_| {
        OperationError::new(ErrorCode::InvalidParameter, "invalid game profile options")
    })
}

fn report<T: Serialize>(report: T) -> Result<Value, OperationError> {
    serde_json::to_value(report)
        .map(|report| json!({"report":report}))
        .map_err(|_| {
            OperationError::new(
                ErrorCode::InvalidInput,
                "game result could not be serialized",
            )
        })
}

pub(super) fn execute(
    id: &str,
    inputs: Value,
    parameters: Value,
    _: super::super::Budget,
    _: Option<super::super::Elapsed<'_>>,
) -> Result<Value, OperationError> {
    match id {
        "game.chess.fen.parse" => report(chess::parse(
            &field::<String>(&inputs, "input")?,
            options(parameters)?,
        )?),
        "game.chess.fen.format" => report(chess::format(
            field(&inputs, "position")?,
            options(parameters)?,
        )?),
        "game.chess.moves" => report(chess::moves(
            &field::<String>(&inputs, "fen")?,
            options(parameters)?,
        )?),
        "game.chess.apply" => report(chess::apply(
            &field::<String>(&inputs, "fen")?,
            &field::<profiles::Moves>(&inputs, "moves")?.0,
            options(parameters)?,
        )?),
        "game.chess.pgn.parse" => report(pgn::parse(
            &field::<String>(&inputs, "input")?,
            options(parameters)?,
        )?),
        "game.chess.pgn.format" => {
            Ok(json!({"output":pgn::format(&field(&inputs,"record")?,options(parameters)?)?}))
        }
        "game.latin.validate" => report(grids::validate(
            &field(&inputs, "grid")?,
            None,
            options(parameters)?,
        )?),
        "game.sudoku.validate" => {
            let opts: profiles::SudokuOptions = options(parameters)?;
            report(grids::validate(
                &field(&inputs, "grid")?,
                Some(&opts.layout),
                games::Options {
                    max_work: opts.max_work,
                },
            )?)
        }
        "game.nonogram.line" => report(nonogram::solve(
            &field(&inputs, "line")?,
            options(parameters)?,
        )?),
        "game.cards.shuffle" => report(cards::shuffle(
            &field(&inputs, "deck")?,
            &field(&inputs, "method")?,
            options(parameters)?,
        )?),
        _ => Err(OperationError::new(
            ErrorCode::InvalidInput,
            "unknown game operation",
        )),
    }
}
