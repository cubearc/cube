//! RFC 2045 section 6.7 and 6.8 transfer encodings.
use super::{MIB, Result, invalid, limit};
use crate::encoding;
use schemars::JsonSchema;
use serde::Deserialize;

/// Quoted-printable treatment of hard CRLF pairs.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Text,
    Binary,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default)]
    pub mode: Mode,
}

/// Wrap padded MIME Base64 at 76 columns, with CRLF between lines.
pub fn base64_encode(input: &[u8]) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    let text = encoding::base64_encode(input);
    let mut output = Vec::with_capacity(text.len() + text.len().div_ceil(76) * 2);
    for line in text.as_bytes().chunks(76) {
        if !output.is_empty() {
            output.extend_from_slice(b"\r\n");
        }
        output.extend_from_slice(line);
    }
    Ok(output)
}

/// Ignore explicit MIME whitespace and decode padded Base64 once.
pub fn base64_decode(input: &[u8]) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    let mut compact = Vec::with_capacity(input.len());
    for (offset, &byte) in input.iter().enumerate() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/' | b'=' => compact.push(byte),
            b' ' | b'\t' | b'\r' | b'\n' => (),
            _ => return Err(invalid(offset, "invalid MIME Base64 byte")),
        }
    }
    let text = std::str::from_utf8(&compact).expect("only ASCII Base64 digits admitted");
    encoding::base64_decode(text).map_err(|_| invalid(0, "invalid MIME Base64 padding or extent"))
}

fn line_break(output: &mut Vec<u8>, column: &mut usize, marker: &[u8]) {
    output.extend_from_slice(marker);
    *column = 0;
}

/// Encode quoted-printable without inserting a hard line break.
pub fn quoted_encode(input: &[u8], mode: Mode) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    limit(input.len() * 4, 4 * MIB)?;
    let mut output = Vec::with_capacity(input.len());
    let mut column = 0;
    let mut offset = 0;
    let mut whitespace_end = 0;
    let mut escape_whitespace = false;
    while let Some(&byte) = input.get(offset) {
        if matches!(mode, Mode::Text) && input[offset..].starts_with(b"\r\n") {
            line_break(&mut output, &mut column, b"\r\n");
            offset += 2;
            continue;
        }
        let tail = &input[offset + 1..];
        let trailing = tail.is_empty() || matches!(mode, Mode::Text) && tail.starts_with(b"\r\n");
        if matches!(byte, b' ' | b'\t') && offset >= whitespace_end {
            let width = input[offset..]
                .iter()
                .take_while(|&&b| matches!(b, b' ' | b'\t'))
                .count();
            whitespace_end = offset + width;
            escape_whitespace = whitespace_end == input.len()
                || matches!(mode, Mode::Text) && input[whitespace_end..].starts_with(b"\r\n");
        }
        let literal = matches!(byte, b'!'..=b'<' | b'>'..=b'~')
            || matches!(byte, b' ' | b'\t') && !escape_whitespace;
        let width = if literal { 1 } else { 3 };
        let last_on_line = trailing;
        if column + width > if last_on_line { 76 } else { 75 } {
            line_break(&mut output, &mut column, b"=\r\n");
        }
        if literal {
            output.push(byte);
        } else {
            const HEX: &[u8; 16] = b"0123456789ABCDEF";
            output.extend_from_slice(&[b'=', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
        }
        column += width;
        offset += 1;
    }
    Ok(output)
}

/// Decode canonical physical records and reject malformed transfer escapes.
pub fn quoted_decode(input: &[u8], mode: Mode) -> Result<Vec<u8>> {
    limit(input.len(), MIB)?;
    let mut output = Vec::with_capacity(input.len());
    let mut offset = 0;
    let mut column = 0;
    while let Some(&byte) = input.get(offset) {
        let tail = &input[offset..];
        if tail.starts_with(b"=\r\n") {
            limit_line(column + 1, offset)?;
            column = 0;
            offset += 3;
            continue;
        }
        if tail.starts_with(b"\r\n") && matches!(mode, Mode::Text) {
            output.extend_from_slice(b"\r\n");
            column = 0;
            offset += 2;
            continue;
        }
        if matches!(byte, b' ' | b'\t') {
            let width = tail
                .iter()
                .take_while(|&&b| matches!(b, b' ' | b'\t'))
                .count();
            if tail.len() != width && !tail[width..].starts_with(b"\r\n") {
                output.extend_from_slice(&tail[..width]);
                limit_line(column + width, offset + width)?;
            }
            column += width;
            offset += width;
            continue;
        }
        if byte == b'=' {
            let digit = |index| tail.get(index).and_then(|&b| (b as char).to_digit(16));
            let value = digit(1)
                .zip(digit(2))
                .ok_or_else(|| invalid(offset, "invalid quoted-printable escape"))?;
            output.push((value.0 * 16 + value.1) as u8);
            column += 3;
            offset += 3;
        } else {
            if !matches!(byte, b' '..=b'~' | b'\t') {
                return Err(invalid(offset, "invalid quoted-printable literal"));
            }
            output.push(byte);
            column += 1;
            offset += 1;
        }
        limit_line(column, offset)?;
    }
    Ok(output)
}

fn limit_line(column: usize, offset: usize) -> Result<()> {
    if column > 76 {
        return Err(invalid(offset, "quoted-printable line exceeds 76 columns"));
    }
    Ok(())
}
