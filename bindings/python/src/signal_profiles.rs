//! Native bindings for the offline signal profile catalog.
use super::{discrete_transport::typed_value, file_error, image::PyImage, structured};
use cube_core::{
    encoding,
    errors::{ErrorCode, OperationError},
    media::signal::profiles::{MAX_DOCUMENT, OPERATIONS},
    operations::execution::{self, Budget, InvocationError},
};
use pyo3::{
    prelude::*,
    types::{PyBytes, PyDict},
};
use serde_json::{Map, Value, json};

fn error(id: &'static str, code: ErrorCode, msg: &'static str) -> PyErr {
    file_error(OperationError::new(code, msg).operation(id))
}

fn logical_bytes(value: &Bound<'_, PyAny>, limit: usize, id: &'static str) -> PyResult<Value> {
    let bytes = value.cast::<PyBytes>()?.as_bytes();
    if bytes.len().div_ceil(3) > limit / 4 {
        return Err(error(
            id,
            ErrorCode::ResourceLimit,
            "byte input exceeds the signal document budget",
        ));
    }
    Ok(json!({"base64":encoding::base64_encode(bytes)}))
}

fn record_input(value: &Bound<'_, PyAny>, limit: usize, id: &'static str) -> PyResult<Value> {
    let Ok(record) = value.cast::<PyDict>() else {
        return typed_value(value, limit, id);
    };
    for (outer, leaf) in [("pcm", "data"), ("source", "smf")] {
        if let Some(item) = record.get_item(outer)?
            && let Ok(item) = item.cast::<PyDict>()
            && let Some(bytes) = item.get_item(leaf)?
            && bytes.is_instance_of::<PyBytes>()
        {
            let normalized = item.copy()?;
            normalized.set_item(
                leaf,
                structured(value.py(), &logical_bytes(&bytes, limit, id)?)?,
            )?;
            let normalized_record = record.copy()?;
            normalized_record.set_item(outer, normalized)?;
            return typed_value(normalized_record.as_any(), limit, id);
        }
    }
    typed_value(value, limit, id)
}

/// Execute a reviewed signal profile with builtin numeric and record types.
#[pyfunction]
pub fn execute_signal_profile(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    let descriptor = OPERATIONS
        .iter()
        .find(|descriptor| descriptor.id == operation)
        .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("unknown signal profile"))?;
    let id = descriptor.id;
    let contract = descriptor.contract().map_err(file_error)?;
    let bound = |value: Option<u64>| {
        value
            .unwrap_or(MAX_DOCUMENT as u64)
            .min(MAX_DOCUMENT as u64) as usize
    };
    let budget = Budget {
        input_bytes: bound(contract.limits.max_input_bytes),
        output_bytes: bound(contract.limits.max_output_bytes),
        ..Budget::default()
    };
    if inputs.len() > contract.inputs.len() {
        return Err(error(
            id,
            ErrorCode::InvalidInput,
            "unexpected signal profile inputs",
        ));
    }
    let mut named = Map::new();
    for (key, value) in inputs.iter() {
        let key = key.extract::<String>()?;
        let port = contract
            .inputs
            .iter()
            .find(|port| port.name == key)
            .ok_or_else(|| error(id, ErrorCode::InvalidInput, "unexpected signal input"))?;
        let value = if port.semantic_type == "bytes" {
            logical_bytes(&value, budget.input_bytes, id)?
        } else {
            record_input(&value, budget.input_bytes, id)?
        };
        named.insert(key, value);
    }
    let inputs = Value::Object(named);
    let parameters = typed_value(parameters.as_any(), budget.input_bytes, id)?;
    let output = execution::invoke(id, contract.operation_version, &inputs, &parameters, budget)
        .map_err(|error| match error {
            InvocationError::Operation(error) => file_error(error),
            InvocationError::Code(_) => file_error(
                OperationError::new(ErrorCode::InvalidInput, "signal profile invocation failed")
                    .operation(id),
            ),
        })?;
    let result = PyDict::new(py);
    for port in &contract.outputs {
        let Some(value) = output.get(&port.name) else {
            continue;
        };
        match port.semantic_type.as_str() {
            "bytes" => {
                let encoded = value["base64"].as_str().expect("validated byte output");
                let data = encoding::base64_decode(encoded)
                    .map_err(|_| error(id, ErrorCode::InvalidInput, "invalid Core byte output"))?;
                result.set_item(&port.name, PyBytes::new(py, &data))?;
            }
            "image.samples" => {
                let inner = execution::decode_image_samples(value).map_err(file_error)?;
                result.set_item(&port.name, Py::new(py, PyImage { inner })?)?;
            }
            _ => result.set_item(&port.name, structured(py, value)?)?,
        }
    }
    Ok(result.into_any().unbind())
}
