//! Convert a selected representation through an exact byte value.
mod base85;
pub mod profiles;
pub(crate) mod tokens;

use crate::{
    encoding::{self, byte_text, rfc4648},
    errors::OperationError,
    formal_work, text,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const MAX_BYTES: usize = 1 << 20;
pub const MAX_OUTPUT: usize = 16 << 20;
const MAX_WORK: u64 = 64 << 20;
const MAX_BASE58_BYTES: usize = 4096;
const MAX_BASE58_TEXT: usize = MAX_BASE58_BYTES * 138 / 100 + 1;
const CROCKFORD: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

type Result<T> = std::result::Result<T, OperationError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Raw,
    Ascii,
    Utf8,
    Hex,
    Binary,
    Octal,
    Decimal,
    DecimalFixed,
    Base32,
    Base32hex,
    Base64,
    Base64url,
    Base58,
    Ascii85,
    Ascii85Bare,
    Z85,
    Base85Rfc1924Blocks,
    CrockfordBase32Bytes,
}

impl Format {
    pub fn is_raw(self) -> bool {
        self == Self::Raw
    }

    fn tokens(self) -> Option<tokens::Kind> {
        match self {
            Self::Binary => Some(tokens::Kind::Binary),
            Self::Octal => Some(tokens::Kind::Octal),
            Self::Decimal => Some(tokens::Kind::Decimal),
            Self::DecimalFixed => Some(tokens::Kind::DecimalFixed),
            _ => None,
        }
    }

    fn pad_block(self) -> Option<usize> {
        match self {
            Self::Base32 | Self::Base32hex => Some(8),
            Self::Base64 | Self::Base64url => Some(4),
            _ => None,
        }
    }

    fn ascii85(self) -> byte_text::Profile {
        if self == Self::Ascii85 {
            byte_text::Profile::Ascii85
        } else {
            byte_text::Profile::Ascii85Bare
        }
    }

    fn block85(self) -> base85::Profile {
        if self == Self::Z85 {
            base85::Profile::Z85
        } else {
            base85::Profile::Rfc1924Blocks
        }
    }

    fn admits_whitespace(self) -> bool {
        !matches!(self, Self::Raw | Self::Ascii | Self::Utf8) && self.tokens().is_none()
    }

    fn output_bound(self, n: usize, policy: TargetPolicy) -> usize {
        if let Some(kind) = self.tokens() {
            return (n
                * (kind.width().unwrap_or(3) + usize::from(policy.separator.byte().is_some())))
            .saturating_sub(usize::from(policy.separator.byte().is_some()));
        }
        match self {
            Self::Hex => 2 * n,
            Self::Base32 | Self::Base32hex if policy.padding == OutputPadding::Include => {
                n.div_ceil(5) * 8
            }
            Self::Base32 | Self::Base32hex | Self::CrockfordBase32Bytes => (n * 8).div_ceil(5),
            Self::Base64 | Self::Base64url if policy.padding == OutputPadding::Include => {
                n.div_ceil(3) * 4
            }
            Self::Base64 | Self::Base64url => (n * 8).div_ceil(6),
            Self::Base58 => n * 138 / 100 + 1,
            Self::Ascii85 | Self::Ascii85Bare => self.ascii85().max_encoded(n),
            Self::Z85 | Self::Base85Rfc1924Blocks => n.div_ceil(4) * 5,
            _ => n,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    #[default]
    Strict,
    Relaxed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Whitespace {
    #[default]
    Reject,
    IgnoreAscii,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum InputPadding {
    #[default]
    Require,
    AllowMissing,
    Forbid,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutputPadding {
    #[default]
    Include,
    Omit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HexCase {
    #[default]
    Lower,
    Upper,
}

pub use tokens::Separator;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceOptions {
    pub whitespace: Option<Whitespace>,
    pub padding: Option<InputPadding>,
    pub allow_hex_prefix: Option<bool>,
    pub lowercase_base32: Option<bool>,
    pub crockford_aliases: Option<bool>,
    pub crockford_hyphens: Option<bool>,
    pub separator: Option<Separator>,
    pub allow_decimal_leading_zeros: Option<bool>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TargetOptions {
    pub padding: Option<OutputPadding>,
    pub hex_case: Option<HexCase>,
    pub separator: Option<Separator>,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub from: Format,
    pub to: Format,
    #[serde(default)]
    pub preset: Preset,
    #[serde(default)]
    pub source: SourceOptions,
    #[serde(default)]
    pub target: TargetOptions,
    pub max_work: Option<u64>,
}

impl Options {
    pub fn new(from: Format, to: Format) -> Self {
        Self {
            from,
            to,
            preset: Preset::Strict,
            source: SourceOptions::default(),
            target: TargetOptions::default(),
            max_work: None,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Input<'a> {
    Bytes(&'a [u8]),
    Text(&'a str),
}

impl Input<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Bytes(bytes) => bytes.len(),
            Self::Text(text) => text.len(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Payload {
    Bytes(Vec<u8>),
    Text(String),
}

impl Payload {
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Bytes(bytes) => bytes,
            Self::Text(text) => text.as_bytes(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, JsonSchema)]
pub struct SourcePolicy {
    pub whitespace: Whitespace,
    pub padding: InputPadding,
    pub allow_hex_prefix: bool,
    pub lowercase_base32: bool,
    pub crockford_aliases: bool,
    pub crockford_hyphens: bool,
    pub separator: Separator,
    pub allow_decimal_leading_zeros: bool,
}

#[derive(Clone, Copy, Debug, Default, Serialize, JsonSchema)]
pub struct TargetPolicy {
    pub padding: OutputPadding,
    pub hex_case: HexCase,
    pub separator: Separator,
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Normalization {
    Whitespace,
    Padding,
    HexPrefix,
    Lowercase,
    CrockfordAlias,
    CrockfordHyphen,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Event {
    pub kind: Normalization,
    pub offset: usize,
    pub count: usize,
}

#[derive(Debug, Default, Serialize, JsonSchema)]
pub struct Changes {
    pub total: usize,
    pub truncated: bool,
    #[schemars(length(max = 256))]
    pub events: Vec<Event>,
}

impl Changes {
    fn add(&mut self, kind: Normalization, offset: usize, count: usize) {
        self.total += 1;
        if self.events.len() < 256 {
            self.events.push(Event {
                kind,
                offset,
                count,
            });
        } else {
            self.truncated = true;
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub from: Format,
    pub to: Format,
    pub preset: Preset,
    pub source: SourcePolicy,
    pub target: TargetPolicy,
    pub input_bytes: usize,
    pub decoded_bytes: usize,
    pub output_bytes: usize,
    pub normalization: Changes,
}

#[derive(Debug)]
pub struct Conversion {
    pub output: Payload,
    pub report: Report,
}

fn allow(provided: bool, relevant: bool, field: &'static str) -> Result<()> {
    if provided && !relevant {
        return Err(
            formal_work::parameter("option does not apply to the selected format").parameter(field),
        );
    }
    Ok(())
}

fn policies(opts: Options) -> Result<(SourcePolicy, TargetPolicy)> {
    let (from, to) = (opts.from, opts.to);
    let source = opts.source;
    let target = opts.target;
    let crockford = from == Format::CrockfordBase32Bytes;
    let relaxed = opts.preset == Preset::Relaxed;
    for (provided, applies, field) in [
        (
            source.whitespace.is_some(),
            from.admits_whitespace(),
            "whitespace",
        ),
        (
            source.padding.is_some(),
            from.pad_block().is_some(),
            "source_padding",
        ),
        (
            source.allow_hex_prefix.is_some(),
            from == Format::Hex,
            "allow_hex_prefix",
        ),
        (
            source.lowercase_base32.is_some(),
            from == Format::Base32,
            "lowercase_base32",
        ),
        (
            source.crockford_aliases.is_some(),
            crockford,
            "crockford_aliases",
        ),
        (
            source.crockford_hyphens.is_some(),
            crockford,
            "crockford_hyphens",
        ),
        (
            source.separator.is_some(),
            from.tokens().is_some(),
            "source_separator",
        ),
        (
            source.allow_decimal_leading_zeros.is_some(),
            from == Format::Decimal,
            "allow_decimal_leading_zeros",
        ),
        (
            target.padding.is_some(),
            to.pad_block().is_some(),
            "target_padding",
        ),
        (target.hex_case.is_some(), to == Format::Hex, "hex_case"),
        (
            target.separator.is_some(),
            to.tokens().is_some(),
            "target_separator",
        ),
        (
            source.separator == Some(Separator::Compact),
            from.tokens().and_then(tokens::Kind::width).is_some(),
            "source_separator",
        ),
        (
            target.separator == Some(Separator::Compact),
            to.tokens().and_then(tokens::Kind::width).is_some(),
            "target_separator",
        ),
    ] {
        allow(provided, applies, field)?;
    }
    let source = SourcePolicy {
        whitespace: source
            .whitespace
            .unwrap_or(if relaxed && from.admits_whitespace() {
                Whitespace::IgnoreAscii
            } else {
                Whitespace::Reject
            }),
        padding: source
            .padding
            .unwrap_or(if relaxed && from.pad_block().is_some() {
                InputPadding::AllowMissing
            } else if from.pad_block().is_some() {
                InputPadding::Require
            } else {
                InputPadding::Forbid
            }),
        allow_hex_prefix: source.allow_hex_prefix.unwrap_or(false),
        lowercase_base32: source
            .lowercase_base32
            .unwrap_or(relaxed && from == Format::Base32),
        crockford_aliases: source.crockford_aliases.unwrap_or(relaxed && crockford),
        crockford_hyphens: source.crockford_hyphens.unwrap_or(relaxed && crockford),
        separator: source.separator.unwrap_or_default(),
        allow_decimal_leading_zeros: source.allow_decimal_leading_zeros.unwrap_or(false),
    };
    let target = TargetPolicy {
        padding: target.padding.unwrap_or(if to.pad_block().is_some() {
            OutputPadding::Include
        } else {
            OutputPadding::Omit
        }),
        hex_case: target.hex_case.unwrap_or_default(),
        separator: target.separator.unwrap_or_default(),
    };
    Ok((source, target))
}

fn ignored(byte: u8, policy: SourcePolicy) -> bool {
    (policy.whitespace == Whitespace::IgnoreAscii
        && matches!(byte, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r'))
        || (policy.crockford_hyphens && byte == b'-')
}

fn original_offset(source: &str, offset: usize, skip_prefix: usize, policy: SourcePolicy) -> usize {
    source
        .bytes()
        .enumerate()
        .filter(|&(_, b)| !ignored(b, policy))
        .nth(offset.saturating_add(skip_prefix))
        .map_or(source.len(), |(index, _)| index)
}

fn normalize(source: &str, policy: SourcePolicy, report: &mut Changes) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(source.len());
    for (offset, byte) in source.bytes().enumerate() {
        if ignored(byte, policy) {
            let event = if byte == b'-' {
                Normalization::CrockfordHyphen
            } else {
                Normalization::Whitespace
            };
            report.add(event, offset, 1);
            continue;
        }
        let replacement = if policy.crockford_aliases {
            match byte.to_ascii_uppercase() {
                b'O' => b'0',
                b'I' | b'L' => b'1',
                upper => upper,
            }
        } else if policy.lowercase_base32 {
            byte.to_ascii_uppercase()
        } else {
            byte
        };
        if replacement != byte {
            let event = if policy.crockford_aliases && replacement != byte.to_ascii_uppercase() {
                Normalization::CrockfordAlias
            } else {
                Normalization::Lowercase
            };
            report.add(event, offset, 1);
        }
        normalized.push(replacement);
    }
    normalized
}

fn bad(offset: usize, message: &'static str) -> OperationError {
    formal_work::invalid(message).offset(offset as u64)
}

fn canonical_padding(
    data: &mut Vec<u8>,
    block: usize,
    policy: InputPadding,
    end: usize,
    changes: &mut Changes,
) -> Result<()> {
    let Some(first) = data.iter().position(|&b| b == b'=') else {
        let needed = (block - data.len() % block) % block;
        if needed != 0 && policy == InputPadding::Require {
            return Err(bad(data.len(), "required canonical padding is missing"));
        }
        if policy == InputPadding::AllowMissing && needed != 0 {
            changes.add(Normalization::Padding, end, needed);
        }
        data.resize(data.len() + needed, b'=');
        return Ok(());
    };
    if let Some(rest) = data[first..].iter().position(|&b| b != b'=') {
        return Err(bad(first + rest, "padding must terminate the value"));
    }
    let expected = (block - first % block) % block;
    if policy == InputPadding::Forbid || expected != data.len() - first {
        return Err(bad(first, "unexpected or noncanonical padding"));
    }
    Ok(())
}

fn crockford() -> &'static data_encoding::Encoding {
    static PROFILE: OnceLock<data_encoding::Encoding> = OnceLock::new();
    PROFILE.get_or_init(|| {
        let mut spec = data_encoding::Specification::new();
        spec.symbols.push_str(CROCKFORD);
        spec.encoding().expect("reviewed Crockford byte alphabet")
    })
}

fn base32_decode(text: &str, format: Format) -> Result<Vec<u8>> {
    let codec = match format {
        Format::Base32 => &data_encoding::BASE32,
        Format::Base32hex => &data_encoding::BASE32HEX,
        _ => crockford(),
    };
    encoding::strict_base32(text, codec)
        .map_err(|e| bad(e.position, "invalid Base32 alphabet, length or tail bits"))
}

fn hex_decode(input: &str) -> Result<Vec<u8>> {
    if let Some(offset) = input.bytes().position(|b| !b.is_ascii_hexdigit()) {
        return Err(bad(offset, "expected an ASCII hexadecimal digit"));
    }
    if !input.len().is_multiple_of(2) {
        return Err(bad(input.len() - 1, "incomplete hexadecimal byte"));
    }
    Ok(encoding::hex_decode(input).expect("hex grammar checked"))
}

fn decode_normalized(input: &str, format: Format, policy: SourcePolicy) -> Result<Vec<u8>> {
    match format {
        Format::Raw => Err(formal_work::parameter("raw format requires byte input")),
        Format::Ascii => text::representation::ascii_encode(input),
        Format::Utf8 => text::to_utf8(input),
        Format::Hex => hex_decode(input),
        Format::Base32 | Format::Base32hex | Format::CrockfordBase32Bytes => {
            base32_decode(input, format)
        }
        Format::Base64 | Format::Base64url => {
            use base64::{
                Engine,
                engine::general_purpose::{STANDARD, URL_SAFE},
            };
            let engine = if format == Format::Base64 {
                &STANDARD
            } else {
                &URL_SAFE
            };
            engine.decode(input).map_err(|error| {
                use base64::DecodeError::*;
                let offset = match error {
                    InvalidByte(i, _) | InvalidLength(i) | InvalidLastSymbol { offset: i, .. } => i,
                    InvalidPadding => input.find('=').unwrap_or(input.len()),
                };
                bad(offset, "invalid Base64 alphabet, length or tail bits")
            })
        }
        Format::Base58 => {
            if input.len() > MAX_BASE58_TEXT {
                return Err(formal_work::resource(
                    "Bitcoin Base58 text exceeds the nonlinear profile limit",
                ));
            }
            bs58::decode(input)
                .with_alphabet(bs58::Alphabet::BITCOIN)
                .into_vec()
                .map_err(|error| {
                    use bs58::decode::Error::*;
                    let offset = match error {
                        InvalidCharacter { index, .. } | NonAsciiCharacter { index } => index,
                        _ => 0,
                    };
                    bad(offset, "invalid Bitcoin Base58 alphabet")
                })
        }
        Format::Ascii85 | Format::Ascii85Bare => format.ascii85().decode(input),
        Format::Z85 | Format::Base85Rfc1924Blocks => format.block85().decode(input),
        format => tokens::decode(
            input,
            format.tokens().expect("token profile"),
            policy.separator,
            policy.allow_decimal_leading_zeros,
            MAX_BYTES,
        ),
    }
}

fn decode(
    source: &str,
    format: Format,
    policy: SourcePolicy,
    changes: &mut Changes,
) -> Result<Vec<u8>> {
    if matches!(format, Format::Ascii | Format::Utf8) {
        return decode_normalized(source, format, policy);
    }
    let mut normalized = normalize(source, policy, changes);
    let prefix = usize::from(
        policy.allow_hex_prefix && (normalized.starts_with(b"0x") || normalized.starts_with(b"0X")),
    ) * 2;
    if prefix != 0 {
        let offset = original_offset(source, 0, 0, policy);
        changes.add(Normalization::HexPrefix, offset, prefix);
        normalized.drain(..prefix);
        if normalized.is_empty() {
            return Err(bad(source.len(), "hexadecimal prefix needs a byte"));
        }
    }
    let remap = |mut error: OperationError| {
        error.offset = error
            .offset
            .map(|offset| original_offset(source, offset as usize, prefix, policy) as u64);
        error
    };
    if let Some(block) = format.pad_block() {
        canonical_padding(
            &mut normalized,
            block,
            policy.padding,
            source.len(),
            changes,
        )
        .map_err(remap)?;
    }
    let normalized =
        std::str::from_utf8(&normalized).expect("normalization changes only ASCII bytes");
    decode_normalized(normalized, format, policy).map_err(remap)
}

fn source_address(input: Input<'_>, format: Format, policy: SourcePolicy, decoded: usize) -> usize {
    let Input::Text(original) = input else {
        return decoded;
    };
    if format.tokens().is_some() {
        if let Some(separator) = policy.separator.byte() {
            if decoded == 0 {
                return 0;
            }
            return original
                .bytes()
                .enumerate()
                .filter(|&(_, byte)| byte == separator)
                .nth(decoded - 1)
                .map_or(0, |(index, _)| index + 1);
        }
        return decoded
            * format
                .tokens()
                .and_then(tokens::Kind::width)
                .expect("fixed token width");
    }
    let mut normalized = original.bytes().filter(|&byte| !ignored(byte, policy));
    let skip = usize::from(
        policy.allow_hex_prefix
            && matches!(
                (normalized.next(), normalized.next()),
                (Some(b'0'), Some(b'x' | b'X'))
            ),
    ) * 2;
    let logical = match format {
        Format::Hex => decoded * 2,
        Format::Base32 | Format::Base32hex | Format::CrockfordBase32Bytes => decoded * 8 / 5,
        Format::Base64 | Format::Base64url => decoded * 8 / 6,
        Format::Z85 | Format::Base85Rfc1924Blocks => (decoded / 4) * 5,
        Format::Base58 => decoded.min(
            original
                .bytes()
                .filter(|&byte| !ignored(byte, policy))
                .take_while(|&byte| byte == b'1')
                .count(),
        ),
        Format::Ascii85 | Format::Ascii85Bare => {
            let first = if format == Format::Ascii85 { 2 } else { 0 };
            let mut bytes = original
                .bytes()
                .filter(|&byte| !ignored(byte, policy))
                .skip(first);
            let mut offset = first;
            for _ in 0..(decoded / 4) {
                let width = if bytes.next() == Some(b'z') { 1 } else { 5 };
                for _ in 1..width {
                    bytes.next();
                }
                offset += width;
            }
            offset
        }
        _ => decoded,
    };
    original_offset(original, logical, skip, policy)
}

fn encode(bytes: Vec<u8>, format: Format, policy: TargetPolicy) -> Result<Payload> {
    let mut output = match format {
        Format::Raw => return Ok(Payload::Bytes(bytes)),
        Format::Ascii => text::representation::ascii_decode(&bytes),
        Format::Utf8 => text::from_utf8(&bytes),
        Format::Hex => {
            let mut value = encoding::hex_encode(&bytes);
            if policy.hex_case == HexCase::Upper {
                value.make_ascii_uppercase();
            }
            Ok(value)
        }
        Format::Base32 => Ok(encoding::base32_encode(&bytes)),
        Format::Base32hex => rfc4648::encode_base32hex(&bytes),
        Format::CrockfordBase32Bytes => Ok(crockford().encode(&bytes)),
        Format::Base64 => Ok(encoding::base64_encode(&bytes)),
        Format::Base64url => rfc4648::encode_base64url(&bytes, rfc4648::Base64Url::default()),
        Format::Base58 => Ok(encoding::base58_encode(&bytes)),
        Format::Ascii85 | Format::Ascii85Bare => format.ascii85().encode(&bytes),
        Format::Z85 | Format::Base85Rfc1924Blocks => format.block85().encode(&bytes),
        format => Ok(tokens::encode(
            &bytes,
            format.tokens().expect("token profile"),
            policy.separator,
        )),
    }?;
    if policy.padding == OutputPadding::Omit && format.pad_block().is_some() {
        output.truncate(output.trim_end_matches('=').len());
    }
    Ok(Payload::Text(output))
}

fn work(size: usize, format: Format) -> u64 {
    let n = size as u64;
    if format == Format::Base58 { n * n } else { n }
}

/// Convert explicitly typed input and report the exact policies and changes.
pub fn convert(input: Input<'_>, opts: Options) -> Result<Conversion> {
    if opts.from.is_raw() != matches!(input, Input::Bytes(_)) {
        return Err(formal_work::parameter(
            "input type does not match the selected source format",
        ));
    }
    let (source, target) = policies(opts)?;
    let input_bytes = input.len();
    let max_work = opts.max_work.unwrap_or(MAX_WORK);
    if max_work > MAX_WORK {
        return Err(
            formal_work::parameter("max_work exceeds the hard ceiling").parameter("max_work")
        );
    }
    if input_bytes > MAX_BYTES || work(input_bytes, opts.from) > max_work {
        return Err(formal_work::resource(
            "conversion input or decode work exceeds its limit",
        ));
    }
    let mut normalization = Changes::default();
    let decoded = match input {
        Input::Bytes(data) => data.to_vec(),
        Input::Text(data) => decode(data, opts.from, source, &mut normalization)?,
    };
    let decoded_bytes = decoded.len();
    if decoded_bytes > MAX_BYTES
        || ((opts.from == Format::Base58 || opts.to == Format::Base58)
            && decoded_bytes > MAX_BASE58_BYTES)
        || opts.to.output_bound(decoded_bytes, target) > MAX_OUTPUT
        || work(input_bytes, opts.from) + work(decoded_bytes, opts.to) > max_work
    {
        return Err(formal_work::resource(
            "conversion payload, output or total work exceeds its limit",
        ));
    }
    let output = encode(decoded, opts.to, target).map_err(|mut error| {
        error.parameter = Some("to");
        error.offset = error
            .offset
            .map(|offset| source_address(input, opts.from, source, offset as usize) as u64);
        error
    })?;
    let report = Report {
        from: opts.from,
        to: opts.to,
        preset: opts.preset,
        source,
        target,
        input_bytes,
        decoded_bytes,
        output_bytes: output.as_bytes().len(),
        normalization,
    };
    Ok(Conversion { output, report })
}
