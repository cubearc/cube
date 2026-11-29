//! Thin ABI qualification over actual Core APIs; algorithms remain in Core.
use cube_core::{
    encoding::conversion::{self, profiles as conversion_profiles},
    errors::{ErrorCode, OperationError},
    games::profiles as games,
    legacy::profiles as legacy,
    media::signal::profiles,
    operations::{contracts, execution},
    pipeline::{self, recipe::Recipe},
    protocol::profiles as protocol,
};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

const MAX_CODEC_INPUT: usize = 1024 * 1024;
const DIRECT_DOCUMENT_BYTES: usize = 4 * 1024 * 1024;
const DIRECT_DOCUMENT_DEPTH: u8 = 32;
const DIRECT_DOCUMENT_NODES: usize = 65536;
const SIGNAL_DOCUMENT_BYTES: usize = 24 * 1024 * 1024;
const SIGNAL_DOCUMENT_NODES: usize = 2 * 262_144 + 16_384;
const LEGACY_BINARY_BYTES: usize = 32 << 20;
const LEGACY_DOCUMENT_NODES: usize = 2_500_000;
const PROTOCOL_VALUE_BYTES: usize = 4 << 20;
const PROTOCOL_DOCUMENT_NODES: usize = 2_500_000;
const SIGNAL_BINARY_BYTES: usize = SIGNAL_DOCUMENT_BYTES / 4 * 3;

#[wasm_bindgen]
pub fn uses_signal_limits(operation: &str) -> bool {
    profiles::OPERATIONS
        .iter()
        .any(|entry| entry.id == operation)
}

#[wasm_bindgen]
pub fn uses_legacy_limits(operation: &str) -> bool {
    legacy::OPERATIONS.iter().any(|entry| entry.id == operation)
}

#[wasm_bindgen]
pub fn uses_protocol_limits(operation: &str) -> bool {
    protocol::OPERATIONS
        .iter()
        .any(|entry| entry.id == operation)
}

#[wasm_bindgen]
pub fn uses_game_limits(operation: &str) -> bool {
    games::OPERATIONS.iter().any(|entry| entry.id == operation)
}

#[wasm_bindgen]
pub fn uses_conversion_limits(operation: &str) -> bool {
    conversion_profiles::OPERATIONS
        .iter()
        .any(|entry| entry.id == operation)
}

#[wasm_bindgen]
pub fn runtime_limits_json() -> String {
    let direct = budget();
    serde_json::json!({
        "linearMemoryBytes": env!("CUBE_WASM_LINEAR_MEMORY_BYTES").parse::<u64>().expect("build-time memory bound"),
        "direct": {
            "inputBytes": direct.input_bytes, "outputBytes": direct.output_bytes,
            "imageSampleBytes": direct.image_sample_bytes, "interpreterMemoryBytes": direct.memory_bytes,
            "interpreterInstructions": direct.instructions,
            "documentBytes": DIRECT_DOCUMENT_BYTES, "documentDepth": DIRECT_DOCUMENT_DEPTH, "documentNodes": DIRECT_DOCUMENT_NODES,
        },
        "signal": {
            "inputBytes": SIGNAL_BINARY_BYTES, "outputBytes": profiles::MAX_DOCUMENT,
            "documentBytes": SIGNAL_DOCUMENT_BYTES, "documentDepth": DIRECT_DOCUMENT_DEPTH,
            "documentNodes": SIGNAL_DOCUMENT_NODES,
        },
        "legacy": {
            "inputBytes": LEGACY_BINARY_BYTES, "outputBytes": 24 << 20,
            "documentBytes": legacy::MAX_DOCUMENT, "documentDepth": DIRECT_DOCUMENT_DEPTH,
            "documentNodes": LEGACY_DOCUMENT_NODES,
        },
        "protocol": {
            "inputBytes": PROTOCOL_VALUE_BYTES, "outputBytes": PROTOCOL_VALUE_BYTES,
            "documentBytes": protocol::MAX_DOCUMENT, "documentDepth": DIRECT_DOCUMENT_DEPTH,
            "documentNodes": PROTOCOL_DOCUMENT_NODES,
        },
        "game": {
            "inputBytes": games::MAX_DOCUMENT, "outputBytes": games::MAX_OUTPUT,
            "documentBytes": games::MAX_DOCUMENT, "documentDepth": DIRECT_DOCUMENT_DEPTH,
            "documentNodes": PROTOCOL_DOCUMENT_NODES,
        },
        "conversion": {
            "inputBytes": conversion::MAX_BYTES, "outputBytes": conversion_profiles::MAX_OUTPUT,
            "documentBytes": conversion_profiles::MAX_DOCUMENT, "documentDepth": DIRECT_DOCUMENT_DEPTH,
            "documentNodes": DIRECT_DOCUMENT_NODES,
        },
        "recipe": {
            "documentBytes": pipeline::json::MAX_DOCUMENT_BYTES, "documentDepth": pipeline::json::MAX_DEPTH,
            "documentNodes": pipeline::json::MAX_NODES, "maxSteps": pipeline::MAX_STEPS,
            "valueBytes": pipeline::MAX_VALUE_BYTES, "workBytes": pipeline::MAX_WORK_BYTES,
            "captureBytes": pipeline::MAX_CAPTURE_BYTES, "parameterBytes": pipeline::MAX_PARAMETER_BYTES,
        },
    }).to_string()
}

fn budget() -> execution::Budget {
    execution::Budget {
        input_bytes: MAX_CODEC_INPUT,
        output_bytes: MAX_CODEC_INPUT,
        image_sample_bytes: MAX_CODEC_INPUT,
        memory_bytes: cube_core::esolang::brainfuck::MAX_MEMORY_BYTES,
        instructions: 1_000_000,
    }
}

fn execution_error(value: execution::Failure) -> String {
    execution_error_at(value, None)
}

fn execution_error_at(value: execution::Failure, operation: Option<&'static str>) -> String {
    let code = match value.0 {
        "unsupported_operation" => "unsupported_operation",
        "invalid_parameter" | "invalid_parameters" | "invalid_pointer" => "invalid_parameter",
        "resource_limit" | "input_limit" | "output_limit" | "numeric_overflow" => "resource_limit",
        "invalid_registration" | "invalid_response" => "runtime_failure",
        "operation_failed" => "operation_failed",
        "unsupported_format" => "unsupported_format",
        "cancelled" => "cancelled",
        "io" => "io",
        _ => "invalid_input",
    };
    serde_json::json!({
        "code": code,
        "message": format!("Core executor rejected the invocation ({})", value.0),
        "reason": value.0,
        "operation": operation,
    })
    .to_string()
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Invocation {
    operation: String,
    version: u32,
    inputs: serde_json::Value,
    #[serde(default = "empty_parameters")]
    parameters: serde_json::Value,
}

fn empty_parameters() -> serde_json::Value {
    serde_json::json!({})
}

#[wasm_bindgen]
pub fn executors_json() -> Result<String, String> {
    let entries = execution::catalog(budget()).map_err(execution_error)?;
    let values = entries
        .into_iter()
        .map(|entry| {
            serde_json::json!({
                "operation": entry.operation,
                "version": entry.contract.operation_version,
                "effects": entry.effects,
                "inputs": entry.inputs,
                "outputs": entry.outputs,
                "parameters": entry.parameters,
            })
        })
        .collect::<Vec<_>>();
    Ok(contracts::canonical_value(serde_json::json!(values)).to_string())
}

#[wasm_bindgen]
pub fn execute_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Direct)
}

/// A separately bounded transport for raw SMF and long PCM recordings.
#[wasm_bindgen]
pub fn execute_signal_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Signal)
}

/// A separately bounded transport for local historical media profiles.
#[wasm_bindgen]
pub fn execute_legacy_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Legacy)
}

/// A bounded document transport for protocol reports and transfer expansion.
#[wasm_bindgen]
pub fn execute_protocol_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Protocol)
}

/// Bounded named game records and reports.
#[wasm_bindgen]
pub fn execute_game_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Game)
}

/// Bounded conversion calls may expand output beyond the default byte ceiling.
#[wasm_bindgen]
pub fn execute_conversion_json(document: &str) -> Result<String, String> {
    invoke_document(document, Transport::Conversion)
}

enum Transport {
    Direct,
    Signal,
    Legacy,
    Protocol,
    Game,
    Conversion,
}

fn invoke_document(document: &str, transport: Transport) -> Result<String, String> {
    let (document_bytes, document_nodes, budget) = match transport {
        Transport::Direct => (DIRECT_DOCUMENT_BYTES, DIRECT_DOCUMENT_NODES, budget()),
        Transport::Signal => (
            SIGNAL_DOCUMENT_BYTES,
            SIGNAL_DOCUMENT_NODES,
            execution::Budget {
                input_bytes: SIGNAL_DOCUMENT_BYTES,
                output_bytes: profiles::MAX_DOCUMENT,
                ..budget()
            },
        ),
        Transport::Conversion => (
            conversion_profiles::MAX_DOCUMENT,
            DIRECT_DOCUMENT_NODES,
            execution::Budget {
                input_bytes: conversion::MAX_BYTES + 4096,
                output_bytes: conversion_profiles::MAX_OUTPUT,
                ..budget()
            },
        ),
        Transport::Game => (
            games::MAX_DOCUMENT,
            PROTOCOL_DOCUMENT_NODES,
            execution::Budget {
                input_bytes: games::MAX_DOCUMENT,
                output_bytes: games::MAX_OUTPUT,
                ..budget()
            },
        ),
        Transport::Protocol => (
            protocol::MAX_DOCUMENT,
            PROTOCOL_DOCUMENT_NODES,
            execution::Budget {
                input_bytes: PROTOCOL_VALUE_BYTES,
                output_bytes: PROTOCOL_VALUE_BYTES,
                ..budget()
            },
        ),
        Transport::Legacy => (
            legacy::MAX_DOCUMENT,
            LEGACY_DOCUMENT_NODES,
            execution::Budget {
                input_bytes: legacy::MAX_DOCUMENT,
                output_bytes: 24 << 20,
                ..budget()
            },
        ),
    };
    let value = pipeline::json::parse_with_limits(
        document,
        document_bytes,
        DIRECT_DOCUMENT_DEPTH,
        document_nodes,
    )
    .map_err(|value| value.diagnostic().to_string())?;
    let request: Invocation = serde_json::from_value(value).map_err(|_| {
        error(OperationError::new(
            ErrorCode::InvalidInput,
            "use an exact named operation invocation",
        ))
    })?;
    let compatible = match transport {
        Transport::Direct => true,
        Transport::Signal => uses_signal_limits(&request.operation),
        Transport::Legacy => uses_legacy_limits(&request.operation),
        Transport::Protocol => uses_protocol_limits(&request.operation),
        Transport::Game => uses_game_limits(&request.operation),
        Transport::Conversion => uses_conversion_limits(&request.operation),
    };
    if !compatible {
        return Err(execution_error(execution::Failure("unsupported_operation")));
    }
    let entry = execution::describe(&request.operation, budget).map_err(execution_error)?;
    if request.version != entry.contract.operation_version {
        return Err(serde_json::json!({
            "code": "incompatible_version",
            "message": "operation version differs from the installed executor",
            "operation": entry.operation,
        })
        .to_string());
    }
    let output = invoke(&request, entry.effects, budget).map_err(|value| match value {
        execution::InvocationError::Code(value) => execution_error_at(value, Some(entry.operation)),
        execution::InvocationError::Operation(value) => error(value),
    })?;
    Ok(contracts::canonical_value(output).to_string())
}

fn error(value: OperationError) -> String {
    serde_json::to_string(&value).expect("operation errors have a JSON representation")
}

fn limit(size: usize, operation: &'static str) -> Result<(), String> {
    if size > MAX_CODEC_INPUT {
        return Err(error(
            OperationError::new(ErrorCode::ResourceLimit, "SDK input exceeds one MiB")
                .operation(operation),
        ));
    }
    Ok(())
}

#[wasm_bindgen]
pub fn encode_base64(input: &[u8]) -> Result<String, String> {
    limit(input.len(), "encoding.base64.encode")?;
    Ok(cube_core::encoding::base64_encode(input))
}

#[wasm_bindgen]
pub fn encode_legacy_base64(input: &[u8]) -> Result<String, String> {
    if input.len() > LEGACY_BINARY_BYTES {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "legacy bytes exceed 32 MiB",
        )));
    }
    Ok(cube_core::encoding::base64_encode(input))
}

#[wasm_bindgen]
pub fn decode_legacy_base64(input: &str) -> Result<Vec<u8>, String> {
    if input.len() > (16_usize << 20).div_ceil(3) * 4 {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "legacy byte output exceeds 16 MiB",
        )));
    }
    cube_core::encoding::base64_decode(input).map_err(|_| {
        error(
            OperationError::new(ErrorCode::InvalidInput, "input is not canonical Base64")
                .operation("encoding.base64.decode"),
        )
    })
}

#[wasm_bindgen]
pub fn encode_signal_base64(input: &[u8]) -> Result<String, String> {
    if input.len() > SIGNAL_BINARY_BYTES {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "signal bytes exceed the document budget",
        )));
    }
    Ok(cube_core::encoding::base64_encode(input))
}

#[wasm_bindgen]
pub fn decode_signal_base64(input: &str) -> Result<Vec<u8>, String> {
    if input.len() > profiles::MAX_DOCUMENT / 3 * 4 {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "signal result exceeds the document budget",
        )));
    }
    decode_canonical_base64(input)
}

#[wasm_bindgen]
pub fn encode_protocol_base64(input: &[u8]) -> Result<String, String> {
    if input.len() > PROTOCOL_VALUE_BYTES {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "protocol bytes exceed four MiB",
        )));
    }
    Ok(cube_core::encoding::base64_encode(input))
}

#[wasm_bindgen]
pub fn decode_protocol_base64(input: &str) -> Result<Vec<u8>, String> {
    if input.len() > PROTOCOL_VALUE_BYTES.div_ceil(3) * 4 {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "protocol byte result exceeds four MiB",
        )));
    }
    let decoded = decode_canonical_base64(input)?;
    if decoded.len() > PROTOCOL_VALUE_BYTES {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "protocol byte result exceeds four MiB",
        )));
    }
    Ok(decoded)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = performance, js_name = now)]
    fn monotonic_now() -> Result<f64, JsValue>;
}
fn invoke(
    request: &Invocation,
    _effects: execution::Effects,
    budget: execution::Budget,
) -> Result<serde_json::Value, execution::InvocationError> {
    #[cfg(target_arch = "wasm32")]
    if _effects == execution::Effects::MonotonicClock {
        let clock_error =
            || OperationError::new(ErrorCode::Io, "monotonic clock is unavailable or invalid");
        let start =
            monotonic_now().map_err(|_| execution::InvocationError::Operation(clock_error()))?;
        if !start.is_finite() {
            return Err(execution::InvocationError::Operation(clock_error()));
        }
        let mut elapsed = || {
            let milliseconds = monotonic_now().map_err(|_| clock_error())? - start;
            std::time::Duration::try_from_secs_f64(milliseconds / 1000.0).map_err(|_| clock_error())
        };
        return execution::invoke_with_clock(
            &request.operation,
            request.version,
            &request.inputs,
            &request.parameters,
            budget,
            &mut elapsed,
        );
    }
    execution::invoke(
        &request.operation,
        request.version,
        &request.inputs,
        &request.parameters,
        budget,
    )
}

#[wasm_bindgen]
pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    limit(input.len(), "encoding.base64.decode")?;
    decode_canonical_base64(input)
}

fn decode_canonical_base64(input: &str) -> Result<Vec<u8>, String> {
    cube_core::encoding::base64_decode(input).map_err(|_| {
        error(
            OperationError::new(ErrorCode::InvalidInput, "input is not canonical Base64")
                .operation("encoding.base64.decode"),
        )
    })
}

fn serialize_catalog(document: &contracts::Document) -> Result<String, String> {
    contracts::serialize_document(document).map_err(error)
}

#[wasm_bindgen]
pub fn catalog_json() -> Result<String, String> {
    serialize_catalog(&contracts::document().map_err(error)?)
}
#[wasm_bindgen]
pub fn catalog_snapshot_json() -> Result<String, String> {
    let document = contracts::document().map_err(error)?;
    let json = serialize_catalog(&document)?;
    let sha256 = cube_core::hashing::sha256(json.trim().as_bytes());
    let identities = document
        .operations
        .iter()
        .map(|contract| {
            let bytes = serde_json::to_vec(contract).expect("canonical contract is serializable");
            serde_json::json!({
                "operation": contract.operation,
                "operation_version": contract.operation_version,
                "contract_sha256": cube_core::hashing::sha256(&bytes),
            })
        })
        .collect::<Vec<_>>();
    Ok(serde_json::json!({ "json": json, "sha256": sha256, "contracts": identities }).to_string())
}

/// Pipeline capabilities are independent of direct-operation bindings.
#[wasm_bindgen]
pub fn pipeline_adapters_json() -> Result<String, String> {
    let adapters = pipeline::supported_adapters()
        .into_iter()
        .map(|adapter| {
            let (input, output) = adapter
                .kinds()
                .map_err(|value| value.diagnostic().to_string())?;
            Ok(serde_json::json!({
                "operation": adapter.operation,
                "version": adapter.version,
                "input_type": input,
                "output_type": output,
                "parameters": adapter.descriptor.parameters,
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(contracts::canonical_value(serde_json::Value::Array(adapters)).to_string())
}

/// Return only Core's redacted plan information; validation executes no steps.
#[wasm_bindgen]
pub fn validate_recipe_json(definition: &str) -> Result<String, String> {
    let recipe = Recipe::parse(definition).map_err(|value| value.diagnostic().to_string())?;
    let value = serde_json::to_value(recipe.info()).expect("typed plan is serializable");
    Ok(contracts::canonical_value(value).to_string())
}

#[wasm_bindgen]
pub fn run_recipe_json(
    definition: &str,
    bindings: &str,
    captures: &[u32],
) -> Result<String, String> {
    if captures.len() > pipeline::MAX_STEPS {
        return Err(error(OperationError::new(
            ErrorCode::ResourceLimit,
            "capture count exceeds the step budget",
        )));
    }
    let recipe = Recipe::parse(definition).map_err(|value| value.diagnostic().to_string())?;
    let bindings =
        pipeline::json::parse(bindings).map_err(|value| value.diagnostic().to_string())?;
    let bindings: BTreeMap<String, pipeline::Value> =
        serde_json::from_value(bindings).map_err(|_| {
            error(OperationError::new(
                ErrorCode::InvalidInput,
                "use exact typed recipe bindings",
            ))
        })?;
    let captures = captures
        .iter()
        .map(|value| *value as usize)
        .collect::<Vec<_>>();
    let result = recipe
        .execute(&bindings, &captures, None)
        .map_err(|value| value.diagnostic().to_string())?;
    let value = serde_json::to_value(result).expect("typed execution is serializable");
    Ok(contracts::canonical_value(value).to_string())
}

#[cfg(test)]
#[path = "../../../../crates/cube-core/tests/support/randomized_fixture.rs"]
mod randomized_fixture;

#[cfg(test)]
mod binding_tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn complete_catalog_fits_the_unchanged_serialized_transport_budget() {
        let document = contracts::document().unwrap();
        let encoded = catalog_json().unwrap();
        assert!(encoded.len() <= contracts::MAX_DOCUMENT_BYTES);
        assert_eq!(
            serde_json::from_str::<Value>(&encoded).unwrap(),
            serde_json::to_value(document).unwrap()
        );
    }

    #[test]
    fn oversized_catalog_is_refused_without_expanding_the_transport_ceiling() {
        let mut document = contracts::document().unwrap();
        document.operations[0].description = "x".repeat(contracts::MAX_DOCUMENT_BYTES);
        let failure: Value =
            serde_json::from_str(&serialize_catalog(&document).unwrap_err()).unwrap();
        assert_eq!(failure["code"], "resource_limit");
    }

    #[test]
    fn direct_errors_keep_safe_parameter_context() {
        let request = json!({"operation":"cipher.book.decode","version":1,
            "inputs":{"input":"0:1"},
            "parameters":{"source":"private-book-sentinel","scheme":"word_character","index_base":1}});
        let error = execute_json(&request.to_string()).unwrap_err();
        let value: Value = serde_json::from_str(&error).unwrap();
        assert_eq!(value["code"], "invalid_input");
        assert_eq!(value["operation"], "cipher.book.decode");
        assert_eq!(value["parameter"], "coordinates");
        assert!(!error.contains("private-book-sentinel"));
    }

    #[test]
    fn historical_native_executors_preserve_typed_error_categories() {
        for (operation, inputs, parameters, code) in [
            (
                "cipher.nomenclator.encode",
                json!({"units":vec!["A";4050]}),
                json!({"definition":{"entries":[{"alternatives":["A"],"codes":["x".repeat(256)]}]}}),
                "resource_limit",
            ),
            (
                "cipher.great_cipher.decode",
                json!({"tokens":["6"]}),
                json!({}),
                "invalid_input",
            ),
            (
                "cipher.vatsyayana",
                json!({"text":"A"}),
                json!({"pairs":[["A","B"],["B","C"]]}),
                "invalid_parameter",
            ),
        ] {
            let request =
                json!({"operation":operation,"version":1,"inputs":inputs,"parameters":parameters});
            let error: Value =
                serde_json::from_str(&execute_json(&request.to_string()).unwrap_err()).unwrap();
            assert_eq!(error["code"], code, "{operation}");
            assert_eq!(error["operation"], operation);
        }
    }

    #[test]
    fn book_cipher_executes_arbitrary_named_inputs() {
        let output = execute_json(
            &json!({
                "operation":"cipher.book.decode", "version":1,
                "inputs":{"input":"1:1,2:1"},
                "parameters":{"source":"another book", "scheme":"word_character", "index_base":1}
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&output).unwrap(),
            json!({"output":"ab"})
        );
    }
    #[test]
    fn canonical_decimal_fields_in_nested_inputs_keep_their_types() {
        let fixtures: Vec<Value> = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../crates/cube-core/src/operations/contracts/conformance.json"
        )))
        .unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f["operation"] == "investigation.profile.run")
            .unwrap();
        let mut inputs = fixture["inputs"].clone();
        inputs["profile"]["budgets"]["max_elapsed_ms"] = json!("5000");
        let request = json!({"operation":fixture["operation"],"version":fixture["operation_version"],"inputs":inputs,"parameters":fixture["parameters"]});
        let output: Value =
            serde_json::from_str(&execute_json(&request.to_string()).unwrap()).unwrap();
        assert_eq!(output, fixture["outputs"]);
    }
    #[test]
    fn every_canonical_binding_matches_independent_known_answers() {
        let fixtures: Vec<Value> = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../crates/cube-core/src/operations/contracts/conformance.json"
        )))
        .unwrap();
        let advertised: Vec<Value> = serde_json::from_str(&executors_json().unwrap()).unwrap();
        let mut failures = Vec::new();
        for fixture in fixtures {
            let op = fixture["operation"].as_str().unwrap();
            if !advertised.iter().any(|entry| entry["operation"] == op) {
                failures.push(format!("{op}: no binding"));
                continue;
            }
            let request = json!({"operation":op,"version":fixture["operation_version"],"inputs":fixture["inputs"],"parameters":fixture["parameters"]});
            match execute_json(&request.to_string()) {
                Ok(value) => {
                    let actual: Value = serde_json::from_str(&value).unwrap();
                    if fixture.get("verification").is_some() {
                        randomized_fixture::verify(&fixture, &actual);
                    } else if actual != fixture["outputs"] {
                        failures.push(format!("{op}: independent known-answer mismatch"));
                    }
                }
                Err(error) => failures.push(format!("{op}: {error}")),
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
