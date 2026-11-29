//! Module-owned operation contracts for offline protocols.
use super::{address, fields, framing, gsm, identifier, mime, ppp, sms, time};
use crate::{
    errors::OperationError,
    operations::{
        Descriptor, Parameter, ParameterType, ParameterValue,
        contracts::{self as c, values},
        execution::Budget,
        metadata as m,
    },
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

const MIB: u64 = 1 << 20;
/// In-memory invocation document, including base64 and structural overhead.
pub const MAX_DOCUMENT: usize = 8 << 20;

#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(JsonSchema, Deserialize)]
#[serde(transparent)]
pub(crate) struct Batch<T>(#[schemars(length(max = 65536))] pub Vec<T>);

#[derive(JsonSchema, Serialize)]
#[serde(transparent)]
pub(crate) struct Pdus(#[schemars(length(max = 128))] pub Vec<values::Bytes>);

const fn port<T: JsonSchema>(name: &'static str, kind: &'static str, required: bool) -> c::Port {
    c::Port {
        name,
        semantic_type: kind,
        schema: c::schema::<T>,
        required,
    }
}
const fn bytes(name: &'static str, required: bool) -> c::Port {
    port::<values::Bytes>(name, "bytes", required)
}
const fn text(name: &'static str, required: bool) -> c::Port {
    port::<String>(name, "text", required)
}
const fn value<T: JsonSchema>(name: &'static str, required: bool) -> c::Port {
    port::<T>(name, "json", required)
}

fn fixture(id: &'static str) -> Result<c::Fixture, OperationError> {
    static FIXTURES: OnceLock<Value> = OnceLock::new();
    let catalog = FIXTURES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures.json")).expect("reviewed protocol fixtures")
    });
    let row = &catalog[id];
    assert!(
        row.is_object(),
        "missing reviewed protocol fixture for {id}"
    );
    Ok(c::Fixture {
        inputs: row["inputs"].clone(),
        parameters: row["parameters"].clone(),
        outputs: row["outputs"].clone(),
    })
}

struct Row {
    contract: c::Entry,
    metadata: m::Metadata,
}

const fn flag(name: &'static str, description: &'static str, default: bool) -> Parameter {
    Parameter {
        name,
        description,
        required: false,
        default: Some(ParameterValue::Boolean(default)),
        constraints: ParameterType::Boolean,
    }
}
const QUOTED: &[Parameter] = &[Parameter {
    name: "mode",
    description: "Treatment of hard CRLF pairs",
    required: false,
    default: Some(ParameterValue::Text("text")),
    constraints: ParameterType::Text {
        choices: &["text", "binary"],
    },
}];
const COBS: &[Parameter] = &[flag("delimited", "Use an explicit zero delimiter", false)];
const SLIP: &[Parameter] = &[
    flag("leading_end", "Use a leading END delimiter", false),
    flag("trailing_end", "Use a trailing END delimiter", true),
];
const PUNYCODE: &[Parameter] = &[flag("prefix", "Use the explicit xn-- wrapper", false)];

macro_rules! row {
    ($id:literal, $slug:literal, $category:literal, $description:literal, $parameters:ty,
     $inputs:expr => $outputs:expr, $in_bytes:expr, $out_bytes:expr, $items:expr, $work:expr,
     $private:literal, $display:literal, $sources:expr, $in_type:literal, $out_type:literal, $specs:expr) => {{
        let descriptor = Descriptor {
            id: $id, category: $category, description: $description,
            input_type: $in_type, output_type: $out_type, parameters: $specs,
            deterministic: true, reversible: None,
            command: concat!("protocol profile ", $slug),
            example: concat!("cube protocol profile ", $slug, " --input request.json"),
        };
        Row {
            contract: c::Entry {
                operation_version: 1, descriptor, inputs: $inputs, outputs: $outputs,
                parameters: c::schema::<$parameters>,
                limits: c::Limits {
                    max_input_bytes: Some($in_bytes), max_output_bytes: Some($out_bytes),
                    max_items: Some($items), max_work: Some($work), max_memory_bytes: Some(24 * MIB),
                },
                fixture: || fixture($id),
            },
            metadata: m::Metadata {
                schema_version: 1, canonical_name: $display, family: "offline_protocol",
                aliases: &[],
                security: m::Security {
                    classification: m::Classification::Encoding, private_input: $private,
                    private_output: $private, sensitive_parameters: &[],
                    limitations: "Operates on explicitly supplied data in memory.",
                },
                profile: m::Profile {
                    variant: $description, alphabet: "Determined by the selected wire or text profile.",
                    key: "No key.", key_advancement: "No keyed state.",
                    block_bits: None, output_bits: None,
                },
                resources: &[],
                resource_notes: "See the operation contract and selected profile for the measured limits.",
                rust_api: "cube_core::protocol",
                python_api: "execute_protocol_profile", references: $sources,
            },
        }
    }};
}

const ROWS: &[Row] = &[
    row!("encoding.mime_base64.encode", "mime-base64-encode", "encoding",
        "Wrap padded MIME Base64 at 76 columns.", Empty, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 4 * MIB, 1, 8 * MIB, false, "Encode MIME BASE64",
        &["https://www.rfc-editor.org/rfc/rfc2045"], "bytes", "bytes", &[]),
    row!("encoding.mime_base64.decode", "mime-base64-decode", "encoding",
        "Decode MIME Base64 with explicit ASCII whitespace.", Empty, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 4 * MIB, 1, 8 * MIB, false, "Decode MIME BASE64",
        &["https://www.rfc-editor.org/rfc/rfc2045"], "bytes", "bytes", &[]),
    row!("encoding.quoted_printable.encode", "quoted-printable-encode", "encoding",
        "Encode RFC 2045 quoted-printable in text or binary mode.", mime::Options, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 4 * MIB, 1, 8 * MIB, false, "Encode QUOTED PRINTABLE",
        &["https://www.rfc-editor.org/rfc/rfc2045"], "bytes", "bytes", QUOTED),
    row!("encoding.quoted_printable.decode", "quoted-printable-decode", "encoding",
        "Decode explicit quoted-printable text or binary mode.", mime::Options, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 4 * MIB, 1, 8 * MIB, false, "Decode QUOTED PRINTABLE",
        &["https://www.rfc-editor.org/rfc/rfc2045"], "bytes", "bytes", QUOTED),
    row!("binary.slip.encode", "slip-encode", "binary",
        "Encode an RFC 1055 SLIP frame using explicit end delimiters.", framing::SlipOptions, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 2 * MIB, 1, 8 * MIB, false, "Encode SLIP",
        &["https://www.rfc-editor.org/rfc/rfc1055"], "bytes", "bytes", SLIP),
    row!("binary.slip.decode", "slip-decode", "binary",
        "Decode one SLIP frame and report its consumed byte count.", framing::SlipOptions, &[bytes("input", true)] => &[bytes("output", true), value::<u32>("consumed", true)],
        2 * MIB + 1024, MIB + 1024, 1, 8 * MIB, false, "Decode SLIP",
        &["https://www.rfc-editor.org/rfc/rfc1055"], "json", "json", &[]),
    row!("binary.cobs.encode", "cobs-encode", "binary",
        "Encode original COBS with an optional zero delimiter.", framing::CobsOptions, &[bytes("input", true)] => &[bytes("output", true)],
        MIB + 1024, 2 * MIB, 1, 8 * MIB, false, "Encode COBS",
        &["https://www.stuartcheshire.org/papers/COBSforToN.pdf"], "bytes", "bytes", COBS),
    row!("binary.cobs.decode", "cobs-decode", "binary",
        "Decode one original COBS record with explicit delimiter policy.", framing::CobsOptions, &[bytes("input", true)] => &[bytes("output", true)],
        2 * MIB + 1024, MIB, 1, 8 * MIB, false, "Decode COBS",
        &["https://www.stuartcheshire.org/papers/COBSforToN.pdf"], "bytes", "bytes", COBS),
    row!("binary.ppp.encode", "ppp-encode", "binary",
        "Encode a bounded RFC 1662 PPP frame over octets or transmission bits.", ppp::EncodeOptions, &[bytes("input", true)] => &[bytes("output", true), value::<u32>("valid_bits", true)],
        MIB + 1024, 4 * MIB, 65536, 16 * MIB, false, "Encode PPP",
        &["https://www.rfc-editor.org/rfc/rfc1662"], "json", "json", &[]),
    row!("binary.ppp.decode", "ppp-decode", "binary",
        "Validate RFC 1662 PPP frames and report header, FCS and payload evidence.", ppp::Options, &[bytes("input", true), value::<u32>("valid_bits", false)] => &[value::<Batch<ppp::Frame>>("frames", true)],
        MIB + 1024, 4 * MIB, 65536, 16 * MIB, false, "Decode PPP",
        &["https://www.rfc-editor.org/rfc/rfc1662"], "json", "json", &[]),
    row!("encoding.punycode.encode", "punycode-encode", "encoding",
        "Encode raw RFC 3492 Punycode with an explicit wrapper option.", address::PunycodeOptions, &[text("input", true)] => &[text("output", true)],
        16384 + 1024, 65536, 4096, 16 * MIB, false, "Encode PUNYCODE",
        &["https://www.rfc-editor.org/rfc/rfc3492"], "text", "text", PUNYCODE),
    row!("encoding.punycode.decode", "punycode-decode", "encoding",
        "Decode raw RFC 3492 Punycode without text normalization.", address::PunycodeOptions, &[text("input", true)] => &[text("output", true)],
        16384 + 1024, 65536, 4096, 16 * MIB, false, "Decode PUNYCODE",
        &["https://www.rfc-editor.org/rfc/rfc3492"], "text", "text", PUNYCODE),
    row!("web.uri.parse", "uri", "web",
        "Parse an absolute RFC 3986 URI or an explicit WHATWG URL.", address::Options, &[text("input", true), text("base", false)] => &[value::<address::Address>("report", true)],
        2 * 65536 + 1024, MIB, 1, 8 * MIB, true, "Parse URI or URL",
        &["https://www.rfc-editor.org/rfc/rfc3986", "https://url.spec.whatwg.org/"], "json", "json", &[]),
    row!("web.http_fields.parse", "http-fields", "web",
        "Inspect a complete HTTP/1.1 field section with ordered byte evidence.", fields::Options, &[bytes("input", true)] => &[value::<fields::Report>("report", true)],
        65536 + 1024, MIB, 1000, 8 * MIB, true, "Parse HTTP field section",
        &["https://datatracker.ietf.org/doc/html/rfc9110", "https://datatracker.ietf.org/doc/html/rfc9112"], "json", "json", &[]),
    row!("text.timestamp.parse", "timestamps", "text",
        "Parse RFC 3339 timestamps and preserve source offsets.", Empty, &[value::<Batch<String>>("items", true)] => &[value::<Batch<time::Timestamp>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Parse RFC 3339 timestamps",
        &["https://www.rfc-editor.org/rfc/rfc3339"], "json", "json", &[]),
    row!("text.timestamp.from_unix", "unix-to-timestamps", "text",
        "Convert signed Unix counts using an explicit unit.", time::UnitOptions, &[value::<Batch<i64>>("items", true)] => &[value::<Batch<time::Timestamp>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Convert Unix time to UTC",
        &["https://www.rfc-editor.org/rfc/rfc3339"], "json", "json", &[]),
    row!("text.timestamp.to_unix", "timestamps-to-unix", "text",
        "Convert known RFC 3339 instants to exact signed Unix counts.", time::UnitOptions, &[value::<Batch<String>>("items", true)] => &[value::<Batch<i64>>("values", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Convert timestamps to Unix time",
        &["https://www.rfc-editor.org/rfc/rfc3339"], "json", "json", &[]),
    row!("text.uuid.parse", "uuid-parse", "text",
        "Parse canonical-layout RFC 9562 UUIDs in network byte order.", Empty, &[value::<Batch<String>>("items", true)] => &[value::<Batch<identifier::Uuid>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Parse UUID",
        &["https://www.rfc-editor.org/rfc/rfc9562"], "json", "json", &[]),
    row!("text.uuid.format", "uuid-format", "text",
        "Format UUID bytes as lowercase hyphenated text with version and variant.", Empty, &[value::<Batch<[u8; 16]>>("items", true)] => &[value::<Batch<identifier::Uuid>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Format UUID",
        &["https://www.rfc-editor.org/rfc/rfc9562"], "json", "json", &[]),
    row!("text.ulid.parse", "ulid-parse", "text",
        "Parse bounded Crockford ULIDs and expose timestamp and randomness.", Empty, &[value::<Batch<String>>("items", true)] => &[value::<Batch<identifier::Ulid>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Parse ULID",
        &["https://github.com/ulid/spec"], "json", "json", &[]),
    row!("text.ulid.format", "ulid-format", "text",
        "Format sixteen network-order bytes as uppercase Crockford ULIDs.", Empty, &[value::<Batch<[u8; 16]>>("items", true)] => &[value::<Batch<identifier::Ulid>>("reports", true)],
        4 * MIB, 4 * MIB, 65536, 8 * MIB, false, "Format ULID",
        &["https://github.com/ulid/spec"], "json", "json", &[]),
    row!("encoding.gsm7.encode", "gsm7-encode", "encoding",
        "Map Unicode scalars to the GSM default and extension alphabets.", Empty, &[text("input", true)] => &[bytes("output", true)],
        MIB + 1024, MIB, 65536, 8 * MIB, false, "Encode GSM7",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123038/18.00.00_60/ts_123038v180000p.pdf"], "json", "json", &[]),
    row!("encoding.gsm7.decode", "gsm7-decode", "encoding",
        "Decode unpacked GSM septets with exact extension handling.", Empty, &[bytes("input", true)] => &[text("output", true)],
        65536 + 1024, MIB, 65536, 8 * MIB, false, "Decode GSM7",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123038/18.00.00_60/ts_123038v180000p.pdf"], "json", "json", &[]),
    row!("encoding.gsm7.pack", "gsm7-pack", "encoding",
        "Pack exact counted SMS septets with explicit initial fill bits.", gsm::Packing, &[bytes("input", true)] => &[bytes("output", true)],
        65536 + 1024, MIB, 65536, 8 * MIB, false, "Pack GSM7",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123038/18.00.00_60/ts_123038v180000p.pdf"], "json", "json", &[]),
    row!("encoding.gsm7.unpack", "gsm7-unpack", "encoding",
        "Unpack exact SMS septets and validate pad and spare bits.", gsm::Packing, &[bytes("input", true)] => &[bytes("output", true)],
        65536 + 1024, MIB, 65536, 8 * MIB, false, "Unpack GSM7",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123038/18.00.00_60/ts_123038v180000p.pdf"], "json", "json", &[]),
    row!("binary.sms.decode", "sms-decode", "binary",
        "Parse bounded SMS-SUBMIT and SMS-DELIVER PDUs.", sms::Options, &[bytes("input", false), value::<Pdus>("pdus", false)] => &[value::<sms::Messages>("reports", true)],
        MIB, MIB, 128, 8 * MIB, true, "Decode SMS",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123040/18.00.00_60/ts_123040v180000p.pdf"], "json", "json", &[]),
    row!("binary.sms.encode", "sms-encode", "binary",
        "Serialize typed bounded SMS-SUBMIT and SMS-DELIVER PDUs.", sms::Options, &[value::<sms::MessageBatch>("messages", true)] => &[bytes("output", false), value::<Pdus>("pdus", true)],
        MIB, MIB, 128, 8 * MIB, true, "Encode SMS",
        &["https://www.etsi.org/deliver/etsi_ts/123000_123099/123040/18.00.00_60/ts_123040v180000p.pdf"], "json", "json", &[]),
];

const fn contracts<const N: usize>() -> [c::Entry; N] {
    let mut list = [ROWS[0].contract; N];
    let mut i = 0;
    while i < N {
        list[i] = ROWS[i].contract;
        i += 1;
    }
    list
}
const fn metadata<const N: usize>() -> [m::Entry; N] {
    let mut list = [m::Entry {
        descriptor: ROWS[0].contract.descriptor,
        metadata: None,
    }; N];
    let mut i = 0;
    while i < N {
        list[i] = m::Entry {
            descriptor: ROWS[i].contract.descriptor,
            metadata: Some(ROWS[i].metadata),
        };
        i += 1;
    }
    list
}
const fn descriptors<const N: usize>() -> [Descriptor; N] {
    let mut list = [ROWS[0].contract.descriptor; N];
    let mut i = 0;
    while i < N {
        list[i] = ROWS[i].contract.descriptor;
        i += 1;
    }
    list
}

pub(crate) const CONTRACTS: &[c::Entry] = &contracts::<{ ROWS.len() }>();
pub(crate) const ANNOTATIONS: &[m::Entry] = &metadata::<{ ROWS.len() }>();
/// Exact module-owned catalog used by the public transports.
pub const OPERATIONS: &[Descriptor] = &descriptors::<{ ROWS.len() }>();

pub(crate) fn bound_budget(operation: &str, mut budget: Budget) -> Budget {
    if let Some(row) = CONTRACTS.iter().find(|row| row.descriptor.id == operation) {
        budget.input_bytes = budget
            .input_bytes
            .min(row.limits.max_input_bytes.unwrap_or(MIB) as usize);
        budget.output_bytes = budget
            .output_bytes
            .min(row.limits.max_output_bytes.unwrap_or(MIB) as usize);
    }
    budget
}
