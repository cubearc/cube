//! Canonical named ports over conversion and transcoding.
use super::{Options, Report};
use crate::{
    errors::OperationError,
    formal_work,
    operations::{Descriptor, Module, contracts as c, execution::Budget, metadata as m},
    text::transcode,
};
use schemars::JsonSchema;
use serde_json::Value;
use std::sync::OnceLock;

const MIB: usize = 1 << 20;

/// Maximum encoded invocation envelope including result metadata.
pub const MAX_DOCUMENT: usize = 18 * MIB;
pub const MAX_OUTPUT: usize = super::MAX_OUTPUT + 64 * 1024;

pub const BYTES_TO_BYTES: &str = "encoding.representation.bytes_to_bytes";
pub const BYTES_TO_TEXT: &str = "encoding.representation.bytes_to_text";
pub const TEXT_TO_BYTES: &str = "encoding.representation.text_to_bytes";
pub const TEXT_TO_TEXT: &str = "encoding.representation.text_to_text";
pub const TRANSCODE: &str = "text.charset.transcode";

const fn bytes<const MAX: usize>(name: &'static str) -> c::Port {
    c::Port {
        name,
        semantic_type: "bytes",
        schema: c::bytes_schema::<MAX>,
        required: true,
    }
}

const fn text<const MAX: usize>(name: &'static str) -> c::Port {
    c::Port {
        name,
        semantic_type: "text",
        schema: c::text_schema::<MAX>,
        required: true,
    }
}

const fn report<T: JsonSchema>() -> c::Port {
    c::Port {
        name: "report",
        semantic_type: "json",
        schema: c::schema::<T>,
        required: true,
    }
}

fn fixture(id: &str) -> Result<c::Fixture, OperationError> {
    static CASES: OnceLock<Value> = OnceLock::new();
    let row = &CASES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures.json")).expect("reviewed conversion fixtures")
    })[id];
    assert!(row.is_object(), "missing reviewed fixture for {id}");
    Ok(c::Fixture {
        inputs: row["inputs"].clone(),
        parameters: row["parameters"].clone(),
        outputs: row["outputs"].clone(),
    })
}

pub const fn id(from_raw: bool, to_raw: bool) -> &'static str {
    match (from_raw, to_raw) {
        (true, true) => BYTES_TO_BYTES,
        (true, false) => BYTES_TO_TEXT,
        (false, true) => TEXT_TO_BYTES,
        (false, false) => TEXT_TO_TEXT,
    }
}

const RFC: &str = "https://www.rfc-editor.org/rfc/rfc4648.html";
const CROCKFORD: &str = "https://www.crockford.com/base32.html";
const Z85: &str = "https://rfc.zeromq.org/spec/32/";
const UNICODE: &str = "https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/";
const LATIN1: &str = "https://www.unicode.org/Public/MAPPINGS/ISO8859/8859-1.TXT";
const WINDOWS: &str = "https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT";

struct Row {
    contract: c::Entry,
    annotation: m::Entry,
}

macro_rules! row {
    ($id:ident, $category:literal, $title:literal, $description:literal,
     $input_kind:literal, $output_kind:literal, $input:expr => $output:expr,
     $params:ty, $report:ty, $limit:expr, $work:expr, $command:literal, $example:literal,
     $rust:literal, $references:expr) => {{
        let descriptor = Descriptor {
            id: $id, category: $category, description: $description,
            input_type: $input_kind, output_type: $output_kind,
            parameters: &[], deterministic: true, reversible: None,
            command: $command, example: $example,
        };
        Row {
            contract: c::Entry {
                operation_version: 1,
                descriptor,
                inputs: &[$input],
                outputs: &[$output, report::<$report>()],
                parameters: c::schema::<$params>,
                limits: c::Limits {
                    max_input_bytes: Some((MIB + 4096) as u64),
                    max_output_bytes: Some($limit as u64),
                    max_items: None,
                    max_work: Some($work),
                    max_memory_bytes: Some((24 * MIB) as u64),
                },
                fixture: || fixture($id),
            },
            annotation: m::Entry {
                descriptor,
                metadata: Some(m::Metadata {
                    schema_version: 1, canonical_name: $title, family: "representation_conversion",
                    aliases: &[],
                    security: m::Security {
                        classification: m::Classification::Encoding,
                        private_input: false, private_output: false, sensitive_parameters: &[],
                        limitations: "Runs on explicitly selected caller data in memory.",
                    },
                    profile: m::Profile {
                        variant: $description, alphabet: "Selected explicitly by the source and target formats.",
                        key: "No key.", key_advancement: "Not applicable.", block_bits: None, output_bits: None,
                    },
                    resources: &[],
                    resource_notes: "The format profile may impose a lower limit than the named operation.",
                    rust_api: $rust, python_api: "execute_conversion", references: $references,
                }),
            },
        }
    }};
}

const ROWS: &[Row] = &[
    row!(BYTES_TO_BYTES, "encoding", "Pass exact bytes through", "Validate and preserve exact raw bytes.",
        "bytes", "bytes", bytes::<MIB>("input") => bytes::<MIB>("output"),
        Options, Report, MIB + 65536, 64 << 20, "convert",
        "cube convert --from raw --to raw --input data.bin --output copy.bin",
        "cube_core::encoding::conversion::convert", &[RFC]),
    row!(BYTES_TO_TEXT, "encoding", "Render bytes as text", "Render raw bytes in an explicit text representation.",
        "bytes", "text", bytes::<MIB>("input") => text::<{ super::MAX_OUTPUT }>("output"),
        Options, Report, MAX_OUTPUT, 64 << 20, "convert",
        "cube convert --from raw --to decimal --input data.bin",
        "cube_core::encoding::conversion::convert", &[RFC, CROCKFORD, Z85]),
    row!(TEXT_TO_BYTES, "encoding", "Decode text to bytes", "Decode one specified representation to raw bytes.",
        "text", "bytes", text::<MIB>("input") => bytes::<MIB>("output"),
        Options, Report, MIB + 65536, 64 << 20, "convert",
        "cube convert --from hex --to raw --text 00ff --output data.bin",
        "cube_core::encoding::conversion::convert", &[RFC, CROCKFORD, Z85]),
    row!(TEXT_TO_TEXT, "encoding", "Convert text representations", "Convert two specified text representations through exact bytes.",
        "text", "text", text::<MIB>("input") => text::<{ super::MAX_OUTPUT }>("output"),
        Options, Report, MAX_OUTPUT, 64 << 20, "convert",
        "cube convert --from base64 --to hex --text AP8=",
        "cube_core::encoding::conversion::convert", &[RFC, CROCKFORD, Z85]),
    row!(TRANSCODE, "text", "Transcode text bytes", "Change the charset of text bytes using explicit BOM and loss policies.",
        "bytes", "bytes", bytes::<MIB>("input") => bytes::<{ transcode::MAX_OUTPUT }>("output"),
        transcode::Options, transcode::Report, transcode::MAX_OUTPUT + 65536, 64 << 20, "text transcode",
        "cube text transcode --from utf8 --to iso8859_1 --text 'é' --output latin1.bin",
        "cube_core::text::transcode::transcode", &[UNICODE, LATIN1, WINDOWS]),
];

const COUNT: usize = ROWS.len();
const CONTRACTS: &[c::Entry] = &{
    let mut output = [ROWS[0].contract; COUNT];
    let mut index = 0;
    while index < COUNT {
        output[index] = ROWS[index].contract;
        index += 1;
    }
    output
};

const ANNOTATIONS: &[m::Entry] = &{
    let mut output = [ROWS[0].annotation; COUNT];
    let mut index = 0;
    while index < COUNT {
        output[index] = ROWS[index].annotation;
        index += 1;
    }
    output
};

pub const OPERATIONS: &[Descriptor] = &{
    let mut output = [ROWS[0].contract.descriptor; COUNT];
    let mut index = 0;
    while index < COUNT {
        output[index] = ROWS[index].contract.descriptor;
        index += 1;
    }
    output
};

pub(crate) const MODULE: Module =
    Module::profiled(OPERATIONS, ANNOTATIONS).with_contracts(CONTRACTS);

pub(crate) fn bound_budget(operation: &str, mut budget: Budget) -> Budget {
    if let Some(row) = CONTRACTS.iter().find(|row| row.descriptor.id == operation) {
        budget.input_bytes = budget.input_bytes.min(MIB + 4096);
        budget.output_bytes = budget.output_bytes.min(
            row.limits
                .max_output_bytes
                .expect("conversion output limit") as usize,
        );
    }
    budget
}

pub(crate) fn preflight(operation: &str, inputs: &Value) -> Result<(), OperationError> {
    let Some(descriptor) = OPERATIONS.iter().find(|row| row.id == operation) else {
        return Ok(());
    };
    let input = &inputs["input"];
    let size = if descriptor.input_type == "text" {
        input.as_str().map(str::len)
    } else {
        input["base64"]
            .as_str()
            .filter(|value| value.len().is_multiple_of(4))
            .map(|value| {
                let padding = value
                    .as_bytes()
                    .iter()
                    .rev()
                    .take(2)
                    .take_while(|&&byte| byte == b'=')
                    .count();
                (value.len() / 4 * 3).saturating_sub(padding)
            })
    };
    if size.is_some_and(|n| n > super::MAX_BYTES) {
        return Err(
            formal_work::resource("conversion input exceeds 1 MiB").operation(descriptor.id)
        );
    }
    Ok(())
}
