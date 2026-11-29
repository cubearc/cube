//! Byte token formatting shared with the standalone binary and octal profiles.
use crate::errors::{ErrorCode, OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Separator {
    #[default]
    Space,
    Comma,
    Colon,
    Compact,
}

impl Separator {
    pub(super) const fn byte(self) -> Option<u8> {
        match self {
            Self::Space => Some(b' '),
            Self::Comma => Some(b','),
            Self::Colon => Some(b':'),
            Self::Compact => None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Binary,
    Octal,
    Decimal,
    DecimalFixed,
}

impl Kind {
    pub(crate) const fn width(self) -> Option<usize> {
        match self {
            Self::Binary => Some(8),
            Self::Octal | Self::DecimalFixed => Some(3),
            Self::Decimal => None,
        }
    }

    const fn radix(self) -> u32 {
        match self {
            Self::Binary => 2,
            Self::Octal => 8,
            Self::Decimal | Self::DecimalFixed => 10,
        }
    }
}

pub(crate) fn encode(data: &[u8], kind: Kind, separator: Separator) -> String {
    let mut result = String::with_capacity(data.len() * (kind.width().unwrap_or(3) + 1));
    for (index, byte) in data.iter().enumerate() {
        if index != 0
            && let Some(sep) = separator.byte()
        {
            result.push(char::from(sep));
        }
        match kind {
            Kind::Binary => write!(result, "{byte:08b}"),
            Kind::Octal => write!(result, "{byte:03o}"),
            Kind::Decimal => write!(result, "{byte}"),
            Kind::DecimalFixed => write!(result, "{byte:03}"),
        }
        .expect("writing to String is infallible");
    }
    result
}

pub(crate) fn decode(
    text: &str,
    kind: Kind,
    separator: Separator,
    allow_leading_zeros: bool,
    max_bytes: usize,
) -> Result<Vec<u8>, OperationError> {
    let mut output = Vec::with_capacity(text.len().min(max_bytes));
    let mut offset = 0;
    let mut push = |token: &[u8]| {
        let bad = || {
            OperationError::new(ErrorCode::InvalidInput, "invalid byte token").offset(offset as u64)
        };
        let width = kind.width();
        if token.is_empty()
            || width.is_some_and(|width| width != token.len())
            || token.len() > width.unwrap_or(3)
            || !token.iter().all(u8::is_ascii_digit)
            || (width.is_none() && !allow_leading_zeros && token.len() > 1 && token[0] == b'0')
        {
            return Err(bad());
        }
        let digits = std::str::from_utf8(token).expect("checked ASCII digits");
        let value = u8::from_str_radix(digits, kind.radix()).map_err(|_| bad())?;
        if output.len() == max_bytes {
            return Err(
                crate::formal_work::resource("byte token count exceeds the payload limit")
                    .offset(offset as u64),
            );
        }
        output.push(value);
        offset += token.len() + usize::from(separator.byte().is_some());
        Ok(())
    };
    if !text.is_empty() {
        if let Some(sep) = separator.byte() {
            for token in text.as_bytes().split(|byte| *byte == sep) {
                push(token)?;
            }
        } else {
            let width = kind.width().ok_or_else(|| {
                crate::formal_work::parameter("compact byte tokens require fixed width")
            })?;
            for token in text.as_bytes().chunks(width) {
                push(token)?;
            }
        }
    }
    Ok(output)
}
