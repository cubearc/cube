//! Bounded offline transports and parsers for caller-supplied data.
use crate::errors::{ErrorCode, OperationError};

pub mod address;
pub mod fields;
pub mod framing;
pub mod gsm;
pub mod identifier;
pub mod mime;
pub mod ppp;
pub mod profiles;
pub mod sms;
pub mod time;

const MIB: usize = 1 << 20;
type Result<T> = std::result::Result<T, OperationError>;

fn invalid(offset: usize, message: &str) -> OperationError {
    OperationError::new(ErrorCode::InvalidInput, message).offset(offset as u64)
}

fn parameter(name: &'static str, message: &str) -> OperationError {
    OperationError::new(ErrorCode::InvalidParameter, message).parameter(name)
}

fn limit(length: usize, maximum: usize) -> Result<()> {
    if length > maximum {
        return Err(OperationError::new(
            ErrorCode::ResourceLimit,
            "protocol size limit exceeded",
        ));
    }
    Ok(())
}
