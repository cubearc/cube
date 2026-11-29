//! Native bindings for the offline signal profile catalog.
use super::{discrete_transport::typed_value, file_error, image::PyImage, structured};
use cube_core::{
    encoding::{self, conversion::profiles as conversion},
    errors::{ErrorCode, OperationError},
    games::profiles as games,
    legacy::profiles as legacy,
    media::signal::profiles as signal,
    operations::Descriptor,
    operations::execution::{self, Budget, InvocationError},
    protocol::profiles as protocol,
};
use pyo3::{
    prelude::*,
    types::{PyBytes, PyDict, PyString},
};
use serde_json::{Map, Value, json};

fn error(id: &'static str, code: ErrorCode, msg: &'static str) -> PyErr {
    file_error(OperationError::new(code, msg).operation(id))
}

fn logical_bytes(
    value: &Bound<'_, PyAny>,
    max_encoded: usize,
    id: &'static str,
) -> PyResult<Value> {
    let bytes = value.cast::<PyBytes>()?.as_bytes();
    if bytes.len().div_ceil(3) > max_encoded / 4 {
        return Err(error(
            id,
            ErrorCode::ResourceLimit,
            "byte input exceeds the profile document budget",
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
    execute_profile(py, operation, inputs, parameters, Catalog::Signal)
}

/// Execute an offline historical profile using named Python values and native byte ports.
#[pyfunction]
pub fn execute_legacy_profile(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    execute_profile(py, operation, inputs, parameters, Catalog::Legacy)
}

/// Execute an offline protocol profile with named Python values and byte ports.
#[pyfunction]
pub fn execute_protocol_profile(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    execute_profile(py, operation, inputs, parameters, Catalog::Protocol)
}

/// Execute an offline game profile with named Python values.
#[pyfunction]
pub fn execute_game_profile(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    execute_profile(py, operation, inputs, parameters, Catalog::Game)
}

/// Execute the same named byte and text conversions as the installed Core.
#[pyfunction]
pub fn execute_conversion(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
) -> PyResult<Py<PyAny>> {
    execute_profile(py, operation, inputs, parameters, Catalog::Conversion)
}

enum Catalog {
    Signal,
    Legacy,
    Protocol,
    Game,
    Conversion,
}

impl Catalog {
    fn settings(&self) -> (&'static [Descriptor], usize) {
        match self {
            Self::Signal => (signal::OPERATIONS, signal::MAX_DOCUMENT),
            Self::Legacy => (legacy::OPERATIONS, legacy::MAX_DOCUMENT),
            Self::Protocol => (protocol::OPERATIONS, protocol::MAX_DOCUMENT),
            Self::Game => (games::OPERATIONS, games::MAX_DOCUMENT),
            Self::Conversion => (conversion::OPERATIONS, conversion::MAX_DOCUMENT),
        }
    }
}

fn execute_profile(
    py: Python<'_>,
    operation: &str,
    inputs: &Bound<'_, PyDict>,
    parameters: &Bound<'_, PyDict>,
    catalog: Catalog,
) -> PyResult<Py<PyAny>> {
    let (operations, max_document) = catalog.settings();
    let descriptor = operations
        .iter()
        .find(|descriptor| descriptor.id == operation)
        .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("unknown typed profile"))?;
    let id = descriptor.id;
    let contract = descriptor.contract().map_err(file_error)?;
    let bound = |value: Option<u64>| {
        value
            .unwrap_or(max_document as u64)
            .min(max_document as u64) as usize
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
            "unexpected profile inputs",
        ));
    }
    let mut named = Map::new();
    for (key, value) in inputs.iter() {
        let key = key.extract::<String>()?;
        let port = contract
            .inputs
            .iter()
            .find(|port| port.name == key)
            .ok_or_else(|| error(id, ErrorCode::InvalidInput, "unexpected profile input"))?;
        let value = if port.semantic_type == "bytes" {
            let encoded_bound = match catalog {
                Catalog::Signal => budget.input_bytes,
                Catalog::Legacy | Catalog::Protocol | Catalog::Game | Catalog::Conversion => {
                    budget.input_bytes.div_ceil(3) * 4
                }
            };
            logical_bytes(&value, encoded_bound, id)?
        } else if !matches!(catalog, Catalog::Signal) && port.semantic_type == "text" {
            let text = value.cast::<PyString>()?.to_str()?;
            if text.len() > budget.input_bytes {
                return Err(error(
                    id,
                    ErrorCode::ResourceLimit,
                    "text input exceeds the profile budget",
                ));
            }
            json!(text)
        } else {
            match catalog {
                Catalog::Signal => record_input(&value, budget.input_bytes, id)?,
                Catalog::Legacy => typed_value(&value, budget.input_bytes, id)?,
                Catalog::Protocol | Catalog::Game | Catalog::Conversion => {
                    cube_core::operations::contracts::canonical_value(typed_value(
                        &value,
                        budget.input_bytes,
                        id,
                    )?)
                }
            }
        };
        named.insert(key, value);
    }
    let inputs = Value::Object(named);
    let parameters = typed_value(parameters.as_any(), budget.input_bytes, id)?;
    let output = execution::invoke(id, contract.operation_version, &inputs, &parameters, budget)
        .map_err(|error| match error {
            InvocationError::Operation(error) => file_error(error),
            InvocationError::Code(_) => file_error(
                OperationError::new(ErrorCode::InvalidInput, "typed profile invocation failed")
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
            _ => {
                let converted = structured(py, value)?;
                if id == "game.nonogram.line"
                    && let Some(count) = value["solution_count"].as_str()
                {
                    let exact = count
                        .parse::<u128>()
                        .expect("validated exact solution count");
                    converted
                        .bind(py)
                        .cast::<PyDict>()?
                        .set_item("solution_count", exact)?;
                }
                result.set_item(&port.name, converted)?;
            }
        }
    }
    Ok(result.into_any().unbind())
}
