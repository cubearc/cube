//! Ordered, byte-exact HTTP/1.1 field sections without body interpretation.
use super::{Result, invalid, limit};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default)]
    pub allow_obs_fold: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Field {
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub raw: Vec<u8>,
    pub value: Vec<u8>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub fields: Vec<Field>,
    pub consumed: usize,
}

fn token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^`_|~".contains(&byte)
}

fn ows(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

fn trim(input: &[u8]) -> &[u8] {
    let start = input
        .iter()
        .position(|&byte| !ows(byte))
        .unwrap_or(input.len());
    let end = input
        .iter()
        .rposition(|&byte| !ows(byte))
        .map_or(start, |index| index + 1);
    &input[start..end]
}

fn validate_value(input: &[u8], offset: usize) -> Result<()> {
    if let Some(index) = input
        .iter()
        .position(|&byte| byte < 32 && byte != b'\t' || byte == 127)
    {
        return Err(invalid(offset + index, "forbidden HTTP field value byte"));
    }
    Ok(())
}

/// Parse one complete field section terminated by an empty CRLF line.
pub fn parse(input: &[u8], allow_obs_fold: bool) -> Result<Report> {
    limit(input.len(), 64 * 1024)?;
    let mut fields: Vec<Field> = Vec::new();
    let mut offset = 0;
    loop {
        let tail = &input[offset..];
        let newline = tail
            .iter()
            .position(|&byte| byte == b'\n')
            .ok_or_else(|| invalid(offset, "incomplete HTTP field section"))?;
        let line = tail[..newline]
            .strip_suffix(b"\r")
            .ok_or_else(|| invalid(offset + newline, "HTTP fields require CRLF"))?;
        limit(line.len(), 8192)?;
        let end = offset + newline + 1;
        if line.is_empty() {
            if end != input.len() {
                return Err(invalid(end, "bytes after HTTP field section"));
            }
            return Ok(Report {
                fields,
                consumed: end,
            });
        }
        if ows(line[0]) {
            let field = fields
                .last_mut()
                .filter(|_| allow_obs_fold)
                .ok_or_else(|| invalid(offset, "obsolete HTTP field folding"))?;
            validate_value(line, offset)?;
            field.raw.extend_from_slice(b"\r\n");
            field.raw.extend_from_slice(line);
            field.value.push(b' ');
            field.value.extend_from_slice(trim(line));
            field.end = end;
        } else {
            limit(fields.len() + 1, 1000)?;
            let colon = line
                .iter()
                .position(|&byte| byte == b':')
                .ok_or_else(|| invalid(offset, "missing HTTP field colon"))?;
            let (name, value) = (&line[..colon], &line[colon + 1..]);
            if name.is_empty() || !name.iter().copied().all(token) {
                return Err(invalid(offset, "invalid HTTP field name"));
            }
            validate_value(value, offset + colon + 1)?;
            fields.push(Field {
                start: offset,
                end,
                name: std::str::from_utf8(name).expect("ASCII field name").into(),
                raw: value.into(),
                value: trim(value).into(),
            });
        }
        offset = end;
    }
}
