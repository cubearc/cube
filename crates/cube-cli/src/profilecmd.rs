//! Shared document input at the CLI boundary for typed profiles.
use cube_core::{
    errors::{ErrorCode, OperationError},
    operations::execution::{self, Budget},
};
use serde_json::Value;
use std::error::Error;

pub(crate) fn invoke(
    input: crate::Input,
    id: &'static str,
    limit: usize,
) -> Result<(Value, Budget), Box<dyn Error>> {
    let raw = input.read_bounded(limit, id)?;
    let request = cube_core::pipeline::json::parse_with_limits(
        std::str::from_utf8(&raw)?,
        limit,
        20,
        2_500_000,
    )
    .map_err(|failure| (*failure.error).operation(id))?;
    let valid = request.as_object().is_some_and(|fields| {
        fields.len() == 2 && fields.contains_key("inputs") && fields.contains_key("parameters")
    });
    if !valid {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "request needs exactly inputs and parameters",
        )
        .operation(id)
        .into());
    }
    let budget = Budget {
        input_bytes: limit,
        output_bytes: limit,
        ..Budget::default()
    };
    Ok((
        execution::invoke(id, 1, &request["inputs"], &request["parameters"], budget)?,
        budget,
    ))
}
