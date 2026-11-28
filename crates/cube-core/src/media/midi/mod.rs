//! Offline Standard MIDI File structures and exact musical time calculations.
pub mod file;
pub mod pitch;
pub mod time;

use crate::errors::{ErrorCode, OperationError};

fn invalid(message: &'static str) -> OperationError {
    OperationError::new(ErrorCode::InvalidInput, message)
}

fn limit(message: &'static str) -> OperationError {
    OperationError::new(ErrorCode::ResourceLimit, message)
}
