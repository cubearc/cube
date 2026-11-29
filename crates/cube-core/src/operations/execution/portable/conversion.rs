//! Translate named ports into typed Core conversion inputs.
use super::{bytes, field};
use crate::{
    encoding::conversion::{self, Input, Payload, profiles},
    errors::OperationError,
    formal_work,
    operations::execution::byte_value,
    text::transcode,
};
use serde_json::{Value, json};

pub(super) fn supports(operation: &str) -> bool {
    profiles::OPERATIONS.iter().any(|row| row.id == operation)
}

pub(super) fn execute(
    operation: &str,
    inputs: Value,
    parameters: Value,
    _: super::super::Budget,
    _: Option<super::super::Elapsed<'_>>,
) -> Result<Value, OperationError> {
    if operation == profiles::TRANSCODE {
        let options = serde_json::from_value(parameters)
            .map_err(|_| formal_work::parameter("invalid charset options"))?;
        let result = transcode::transcode(&bytes(&inputs["input"])?, options)?;
        return Ok(json!({"output": byte_value(result.output), "report": result.report}));
    }
    let options: conversion::Options = serde_json::from_value(parameters)
        .map_err(|_| formal_work::parameter("invalid representation options"))?;
    let from_raw = options.from.is_raw();
    if operation != profiles::id(from_raw, options.to.is_raw()) {
        return Err(formal_work::parameter(
            "selected formats do not match the operation port types",
        ));
    }
    let result = if from_raw {
        conversion::convert(Input::Bytes(&bytes(&inputs["input"])?), options)?
    } else {
        conversion::convert(Input::Text(&field::<String>(&inputs, "input")?), options)?
    };
    let output = match result.output {
        Payload::Bytes(value) => byte_value(value),
        Payload::Text(value) => Value::String(value),
    };
    Ok(json!({"output": output, "report": result.report}))
}
