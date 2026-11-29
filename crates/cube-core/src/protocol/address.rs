//! Raw Punycode, RFC 3986 URI grammar and the WHATWG URL parser.
use super::{MIB, Result, invalid, limit, parameter};
use fluent_uri::Uri;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, collections::BTreeSet};
use url::{Position, Url};

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PunycodeOptions {
    #[serde(default)]
    pub prefix: bool,
}

/// Encode an exact Unicode scalar stream using the RFC 3492 Bootstring profile.
pub fn punycode_encode(input: &str, prefix: bool) -> Result<String> {
    limit(input.len(), 16_384)?;
    let count = input.chars().count();
    limit(count, 4096)?;
    let distinct = input
        .chars()
        .filter(|ch| !ch.is_ascii())
        .collect::<BTreeSet<_>>()
        .len();
    // The reviewed idna encoder visits all scalars twice per distinct non-ASCII
    // value. Reserve bounded per-scalar integer and bias work independently.
    limit(count * (2 * distinct + 32), 16 * MIB)?;
    let payload =
        idna::punycode::encode_str(input).ok_or_else(|| invalid(0, "Punycode integer overflow"))?;
    let output = if prefix {
        format!("xn--{payload}")
    } else {
        payload
    };
    limit(output.len(), 65_536)?;
    Ok(output)
}

/// Decode the explicit wrapper and preserve ASCII basics exactly.
pub fn punycode_decode(input: &str, prefix: bool) -> Result<String> {
    limit(input.len(), 16_384)?;
    let payload = if prefix {
        input
            .strip_prefix("xn--")
            .ok_or_else(|| invalid(0, "missing explicit Punycode prefix"))?
    } else {
        input
    };
    let basics = payload.rfind('-').unwrap_or(0);
    limit(basics, 4096)?;
    let digits = payload.len() - basics;
    // In the external idna decoder each suffix byte may create an insertion.
    // The triangular bound accounts for shifting earlier insertion positions.
    limit(
        digits * (digits.saturating_sub(1)) / 2 + digits * 32,
        16 * MIB,
    )?;
    let output = idna::punycode::decode_to_string(payload)
        .ok_or_else(|| invalid(0, "invalid Punycode digits, integer or scalar"))?;
    limit(output.chars().count(), 4096)?;
    limit(output.len(), 65_536)?;
    Ok(output)
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Grammar {
    Rfc3986,
    Whatwg,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Grammar,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Address {
    pub original: String,
    pub scheme: String,
    pub authority: Option<String>,
    pub host: Option<String>,
    pub port: Option<String>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
    pub canonical: String,
    pub validation_warnings: Vec<&'static str>,
}

fn rfc(input: &str) -> Result<Address> {
    let uri = Uri::parse(input).map_err(|error| invalid(error.index(), "invalid RFC 3986 URI"))?;
    let authority = uri.authority();
    Ok(Address {
        original: input.into(),
        scheme: uri.scheme().as_str().into(),
        authority: authority.map(|a| a.as_str().into()),
        host: authority.map(|a| a.host().into()),
        port: authority.and_then(|a| a.port().map(|p| p.as_str().into())),
        path: uri.path().as_str().into(),
        query: uri.query().map(|value| value.as_str().into()),
        fragment: uri.fragment().map(|value| value.as_str().into()),
        canonical: uri.normalize().as_str().into(),
        validation_warnings: Vec::new(),
    })
}

fn whatwg(input: &str, base: Option<&str>) -> Result<Address> {
    let base = base
        .map(Url::parse)
        .transpose()
        .map_err(|_| parameter("base", "invalid absolute WHATWG base URL"))?;
    let warnings = RefCell::new(Vec::new());
    let warn = |notice: url::SyntaxViolation| {
        let mut notices = warnings.borrow_mut();
        let description = notice.description();
        if !notices.contains(&description) {
            notices.push(description);
        }
    };
    let url = Url::options()
        .base_url(base.as_ref())
        .syntax_violation_callback(Some(&warn))
        .parse(input)
        .map_err(|_| invalid(0, "invalid WHATWG URL"))?;
    Ok(Address {
        original: input.into(),
        scheme: url.scheme().into(),
        authority: url
            .has_authority()
            .then(|| url[Position::BeforeUsername..Position::AfterPort].into()),
        host: url.host_str().map(String::from),
        port: url.port().map(|value| value.to_string()),
        path: url.path().into(),
        query: url.query().map(String::from),
        fragment: url.fragment().map(String::from),
        canonical: url.as_str().into(),
        validation_warnings: warnings.into_inner(),
    })
}

/// Parse a supplied URI or URL. Only WHATWG accepts an explicit base.
pub fn parse(input: &str, base: Option<&str>, profile: Grammar) -> Result<Address> {
    limit(input.len(), 65_536)?;
    limit(base.map_or(0, str::len), 65_536)?;
    let result = match (profile, base) {
        (Grammar::Rfc3986, None) => rfc(input)?,
        (Grammar::Rfc3986, Some(_)) => {
            return Err(parameter(
                "base",
                "RFC 3986 profile requires an absolute URI",
            ));
        }
        (Grammar::Whatwg, base) => whatwg(input, base)?,
    };
    // Bound serialized, escaped text across the original and canonical fields.
    let serialized = serde_json::to_vec(&result).map_err(|_| invalid(0, "invalid URL report"))?;
    limit(serialized.len(), MIB)?;
    Ok(result)
}
