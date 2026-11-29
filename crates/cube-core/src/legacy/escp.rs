//! Epson ESC/P 2 command framing for a reviewed 24-pin subset.
use super::layout::{Span, bound, invalid, le16, resource, slice};
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    #[serde(rename = "escp2_24_pin")]
    Escp2,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Token {
    Text {
        offset: u32,
        length: u32,
    },
    Control {
        offset: u32,
        byte: u8,
    },
    Command {
        source: Span,
        command: u8,
        #[serde(skip_serializing_if = "Option::is_none")]
        argument: Option<u8>,
        #[serde(skip_serializing_if = "Option::is_none")]
        payload: Option<Span>,
    },
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub tokens: Vec<Token>,
}

fn command(data: &[u8], start: usize) -> Result<(Token, usize), OperationError> {
    let code = slice(data, start + 1, 1)?[0];
    let payload_start = start + 2;
    let (argument, payload, end) = match code {
        b'@' | b'0' | b'2' | b'E' | b'F' | b'4' | b'5' | b'G' | b'H' => (None, None, payload_start),
        b'3' | b'+' | b'-' => {
            let value = slice(data, payload_start, 1)?[0];
            if code == b'-' && !matches!(value, 0 | 1 | b'0' | b'1') {
                return Err(invalid(payload_start, "invalid Epson underline argument"));
            }
            (Some(value), None, payload_start + 1)
        }
        b'D' | b'B' => {
            let maximum = if code == b'D' { 32 } else { 16 };
            let mut previous = 0;
            let count = (0..=maximum)
                .find_map(|index| {
                    let position = payload_start + index;
                    match data.get(position).copied() {
                        Some(0) => Some(Ok(index)),
                        Some(value) if value > previous && index < maximum => {
                            previous = value;
                            None
                        }
                        _ => Some(Err(invalid(
                            position,
                            "invalid or unterminated Epson tab stops",
                        ))),
                    }
                })
                .expect("bounded tab scan")?;
            (
                None,
                Some(Span::new(payload_start, count)),
                payload_start + count + 1,
            )
        }
        b'*' => {
            let mode = slice(data, payload_start, 1)?[0];
            let columns = le16(data, payload_start + 1)?;
            if columns > 8191 {
                return Err(invalid(
                    payload_start + 2,
                    "Epson bit-image column count exceeds 8191",
                ));
            }
            let bytes_per_column = match mode {
                0..=4 | 6 => 1,
                32 | 33 | 38..=40 => 3,
                _ => {
                    return Err(invalid(
                        payload_start,
                        "unknown Epson 24-pin bit-image mode",
                    ));
                }
            };
            let length = usize::from(columns) * bytes_per_column;
            let payload_start = payload_start + 3;
            slice(data, payload_start, length)?;
            (
                Some(mode),
                Some(Span::new(payload_start, length)),
                payload_start + length,
            )
        }
        _ => return Err(invalid(start + 1, "unsupported Epson escape command")),
    };
    Ok((
        Token::Command {
            source: Span::new(start, end - start),
            command: code,
            argument,
            payload,
        },
        end,
    ))
}

/// Inspect exact command and payload offsets, stopping on the first invalid escape.
pub fn inspect(data: &[u8], profile: Profile) -> Result<Report, OperationError> {
    let Profile::Escp2 = profile;
    bound(data, 1 << 20)?;
    let mut offset = 0;
    let mut tokens = Vec::new();
    while let Some(&byte) = data.get(offset) {
        if tokens.len() == 65536 {
            return Err(resource("Epson stream exceeds 65536 tokens"));
        }
        let start = offset;
        let token = match byte {
            0x1b => {
                let (token, end) = command(data, start)?;
                offset = end;
                token
            }
            0..=31 | 127 => {
                offset += 1;
                Token::Control {
                    offset: start as u32,
                    byte,
                }
            }
            _ => {
                offset = data[start..]
                    .iter()
                    .position(|&byte| byte < 32 || byte == 127)
                    .map_or(data.len(), |length| start + length);
                Token::Text {
                    offset: start as u32,
                    length: (offset - start) as u32,
                }
            }
        };
        tokens.push(token);
    }
    Ok(Report { tokens })
}
