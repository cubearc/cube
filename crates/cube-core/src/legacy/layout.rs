//! Checked offsets common to legacy binary reports.
use crate::errors::{ErrorCode, OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, JsonSchema)]
pub struct Span {
    pub offset: u32,
    pub length: u32,
}
impl Span {
    pub(super) fn new(offset: usize, length: usize) -> Self {
        Self {
            offset: offset as u32,
            length: length as u32,
        }
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

pub(super) fn invalid(offset: usize, message: &str) -> OperationError {
    OperationError::new(ErrorCode::InvalidInput, message).offset(offset as u64)
}
pub(super) fn resource(message: &str) -> OperationError {
    OperationError::new(ErrorCode::ResourceLimit, message)
}
pub(super) fn bound(data: &[u8], max: usize) -> Result<(), OperationError> {
    if data.len() > max {
        Err(resource("legacy source exceeds its byte limit"))
    } else {
        Ok(())
    }
}
pub(super) fn slice(data: &[u8], offset: usize, length: usize) -> Result<&[u8], OperationError> {
    offset
        .checked_add(length)
        .and_then(|end| data.get(offset..end))
        .ok_or_else(|| invalid(offset, "declared region exceeds the source"))
}
pub(super) fn le16(data: &[u8], offset: usize) -> Result<u16, OperationError> {
    Ok(u16::from_le_bytes(
        slice(data, offset, 2)?.try_into().expect("two bytes"),
    ))
}
pub(super) fn le32(data: &[u8], offset: usize) -> Result<u32, OperationError> {
    Ok(u32::from_le_bytes(
        slice(data, offset, 4)?.try_into().expect("four bytes"),
    ))
}
pub(super) fn be16(data: &[u8], offset: usize) -> Result<u16, OperationError> {
    Ok(u16::from_be_bytes(
        slice(data, offset, 2)?.try_into().expect("two bytes"),
    ))
}
pub(super) fn be32(data: &[u8], offset: usize) -> Result<u32, OperationError> {
    Ok(u32::from_be_bytes(
        slice(data, offset, 4)?.try_into().expect("four bytes"),
    ))
}
