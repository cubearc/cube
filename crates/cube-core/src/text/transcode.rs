//! Explicit byte-to-byte transcoding with independent decoding and encoding policies.
use super::representation::{ByteOrder, utf16_scalar};
use crate::{errors::OperationError, formal_work};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::num::NonZeroUsize;

pub const MAX_INPUT: usize = 1 << 20;
pub const MAX_OUTPUT: usize = 4 << 20;
const MAX_DIAGNOSTICS: usize = 256;

type Result<T> = std::result::Result<T, OperationError>;

// Microsoft CP1252 mapping 2.01, 1998-04-15. Zero marks an undefined C1 byte.
const CP1252: [u16; 32] = [
    0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160, 0x2039,
    0x0152, 0, 0x017d, 0, 0, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x02dc,
    0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e, 0x0178,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Charset {
    Ascii,
    Utf8,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
    Iso8859_1,
    Windows1252,
}

impl Charset {
    fn mark(self) -> &'static [u8] {
        match self {
            Self::Utf8 => &[0xef, 0xbb, 0xbf],
            Self::Utf16Le => &[0xff, 0xfe],
            Self::Utf16Be => &[0xfe, 0xff],
            Self::Utf32Le => &[0xff, 0xfe, 0, 0],
            Self::Utf32Be => &[0, 0, 0xfe, 0xff],
            _ => &[],
        }
    }

    fn opposite_mark(self) -> Option<&'static [u8]> {
        match self {
            Self::Utf16Le => Some(Self::Utf16Be.mark()),
            Self::Utf16Be => Some(Self::Utf16Le.mark()),
            Self::Utf32Le => Some(Self::Utf32Be.mark()),
            Self::Utf32Be => Some(Self::Utf32Le.mark()),
            _ => None,
        }
    }

    fn replacement(self) -> char {
        if self.mark().is_empty() {
            '?'
        } else {
            '\u{fffd}'
        }
    }

    fn scalar(self, source: &[u8]) -> Scalar {
        let byte = source[0];
        match self {
            Self::Ascii => match byte.is_ascii() {
                true => Scalar::valid(char::from(byte), 1),
                false => Scalar::invalid(1),
            },
            Self::Iso8859_1 => Scalar::valid(char::from(byte), 1),
            Self::Windows1252 => {
                if (0x80..=0x9f).contains(&byte) {
                    let code = CP1252[usize::from(byte - 0x80)];
                    if code == 0 {
                        Scalar::invalid(1)
                    } else {
                        Scalar::valid(
                            char::from_u32(u32::from(code)).expect("reviewed CP1252 table"),
                            1,
                        )
                    }
                } else {
                    Scalar::valid(char::from(byte), 1)
                }
            }
            Self::Utf8 => utf8_scalar(source),
            Self::Utf16Le | Self::Utf16Be => {
                let order = if self == Self::Utf16Le {
                    ByteOrder::Le
                } else {
                    ByteOrder::Be
                };
                let (value, width) = utf16_scalar(source, order);
                Scalar {
                    value,
                    bytes: NonZeroUsize::new(width).expect("nonempty source"),
                }
            }
            Self::Utf32Le | Self::Utf32Be => {
                let Some(word) = source.first_chunk::<4>() else {
                    return Scalar::invalid(source.len());
                };
                let value = if self == Self::Utf32Le {
                    u32::from_le_bytes(*word)
                } else {
                    u32::from_be_bytes(*word)
                };
                Scalar {
                    value: char::from_u32(value),
                    bytes: NonZeroUsize::new(4).unwrap(),
                }
            }
        }
    }

    fn encode(self, value: char, target: &mut [u8; 4]) -> Option<usize> {
        match self {
            Self::Ascii => {
                if !value.is_ascii() {
                    return None;
                }
                target[0] = value as u8;
                Some(1)
            }
            Self::Iso8859_1 => {
                target[0] = u8::try_from(u32::from(value)).ok()?;
                Some(1)
            }
            Self::Windows1252 => {
                let code = u32::from(value);
                target[0] = if code <= 0x7f || (0xa0..=0xff).contains(&code) {
                    code as u8
                } else {
                    CP1252
                        .iter()
                        .position(|&mapped| u32::from(mapped) == code)? as u8
                        + 0x80
                };
                Some(1)
            }
            Self::Utf8 => Some(value.encode_utf8(target).len()),
            Self::Utf16Le | Self::Utf16Be => {
                let order = if self == Self::Utf16Le {
                    ByteOrder::Le
                } else {
                    ByteOrder::Be
                };
                let mut words = [0; 2];
                let words = value.encode_utf16(&mut words);
                for (output, word) in target.as_chunks_mut::<2>().0.iter_mut().zip(words.iter()) {
                    output.copy_from_slice(&order.pack(*word));
                }
                Some(words.len() * 2)
            }
            Self::Utf32Le | Self::Utf32Be => {
                *target = if self == Self::Utf32Le {
                    u32::from(value).to_le_bytes()
                } else {
                    u32::from(value).to_be_bytes()
                };
                Some(4)
            }
        }
    }

    fn maximum_width(self) -> usize {
        if self.mark().is_empty() { 1 } else { 4 }
    }
}

struct Scalar {
    value: Option<char>,
    bytes: NonZeroUsize,
}

impl Scalar {
    fn valid(value: char, bytes: usize) -> Self {
        Self {
            value: Some(value),
            bytes: NonZeroUsize::new(bytes).expect("nonempty scalar"),
        }
    }
    fn invalid(bytes: usize) -> Self {
        Self {
            value: None,
            bytes: NonZeroUsize::new(bytes).expect("nonempty input"),
        }
    }
}

fn utf8_scalar(source: &[u8]) -> Scalar {
    let width = match source[0] {
        0..=0x7f => return Scalar::valid(char::from(source[0]), 1),
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Scalar::invalid(1),
    };
    let candidate = &source[..source.len().min(width)];
    match std::str::from_utf8(candidate) {
        Ok(text) => Scalar::valid(text.chars().next().expect("one scalar"), width),
        Err(error) => Scalar::invalid(error.error_len().unwrap_or(candidate.len())),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SourceBom {
    #[default]
    Preserve,
    Strip,
    Require,
    Forbid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TargetBom {
    #[default]
    Omit,
    Emit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LossPolicy {
    #[default]
    Strict,
    Replace,
    Ignore,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub from: Charset,
    pub to: Charset,
    pub source_bom: Option<SourceBom>,
    pub target_bom: Option<TargetBom>,
    #[serde(default)]
    pub decode_errors: LossPolicy,
    #[serde(default)]
    pub encode_errors: LossPolicy,
}

impl Options {
    pub fn new(from: Charset, to: Charset) -> Self {
        Self {
            from,
            to,
            source_bom: None,
            target_bom: None,
            decode_errors: LossPolicy::Strict,
            encode_errors: LossPolicy::Strict,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Decode,
    Encode,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Loss {
    pub stage: Stage,
    pub byte_offset: usize,
    pub scalar_offset: usize,
    pub source_length: usize,
    pub policy: LossPolicy,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub from: Charset,
    pub to: Charset,
    pub source_bom: SourceBom,
    pub target_bom: TargetBom,
    pub decode_errors: LossPolicy,
    pub encode_errors: LossPolicy,
    pub consumed_bom: bool,
    pub emitted_bom: bool,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub decode_losses: usize,
    pub encode_losses: usize,
    pub lossy: bool,
    pub truncated: bool,
    #[schemars(length(max = 256))]
    pub diagnostics: Vec<Loss>,
}

impl Report {
    fn loss(
        &mut self,
        stage: Stage,
        byte_offset: usize,
        scalar_offset: usize,
        source_length: usize,
    ) -> Result<LossPolicy> {
        let (counter, policy, message) = match stage {
            Stage::Decode => (
                &mut self.decode_losses,
                self.decode_errors,
                "malformed or undefined source sequence",
            ),
            Stage::Encode => (
                &mut self.encode_losses,
                self.encode_errors,
                "scalar unavailable in target charset",
            ),
        };
        if policy == LossPolicy::Strict {
            return Err(formal_work::invalid(&format!(
                "{message} at source scalar {scalar_offset}"
            ))
            .offset(byte_offset as u64));
        }
        *counter += 1;
        self.lossy = true;
        if self.diagnostics.len() < MAX_DIAGNOSTICS {
            self.diagnostics.push(Loss {
                stage,
                byte_offset,
                scalar_offset,
                source_length,
                policy,
            });
        } else {
            self.truncated = true;
        }
        Ok(policy)
    }
}

#[derive(Debug)]
pub struct Transcoded {
    pub output: Vec<u8>,
    pub report: Report,
}

fn initial_offset(input: &[u8], from: Charset, setting: SourceBom) -> Result<usize> {
    let mark = from.mark();
    if setting == SourceBom::Preserve || mark.is_empty() {
        return Ok(0);
    }
    let matches = input.starts_with(mark);
    let opposite = from
        .opposite_mark()
        .is_some_and(|other| input.starts_with(other));
    match setting {
        SourceBom::Strip | SourceBom::Require if matches => Ok(mark.len()),
        SourceBom::Strip if !opposite => Ok(0),
        SourceBom::Forbid if !matches && !opposite => Ok(0),
        _ => Err(
            formal_work::invalid("signature conflicts with the selected source BOM policy")
                .offset(0),
        ),
    }
}

/// Transcode the caller's bytes and retain original source offsets for loss evidence.
pub fn transcode(input: &[u8], options: Options) -> Result<Transcoded> {
    if input.len() > MAX_INPUT {
        return Err(formal_work::resource("transcode input exceeds 1 MiB"));
    }
    let (from, to) = (options.from, options.to);
    for (given, cs, name) in [
        (options.source_bom.is_some(), from, "source_bom"),
        (options.target_bom.is_some(), to, "target_bom"),
    ] {
        if given && cs.mark().is_empty() {
            return Err(formal_work::parameter("the selected charset has no BOM").parameter(name));
        }
    }
    let source_bom = options.source_bom.unwrap_or_default();
    let target_bom = options.target_bom.unwrap_or_default();
    let mut offset = initial_offset(input, from, source_bom)?;
    let marker = if target_bom == TargetBom::Emit {
        to.mark()
    } else {
        &[]
    };
    let capacity = (input.len() - offset)
        .checked_mul(to.maximum_width())
        .and_then(|n| n.checked_add(marker.len()))
        .ok_or_else(|| formal_work::resource("transcode output expansion overflow"))?;
    let mut output = Vec::with_capacity(capacity.min(MAX_OUTPUT));
    output.extend_from_slice(marker);
    let mut report = Report {
        from,
        to,
        source_bom,
        target_bom,
        decode_errors: options.decode_errors,
        encode_errors: options.encode_errors,
        consumed_bom: offset != 0,
        emitted_bom: !marker.is_empty(),
        input_bytes: input.len(),
        output_bytes: 0,
        decode_losses: 0,
        encode_losses: 0,
        lossy: false,
        truncated: false,
        diagnostics: Vec::new(),
    };
    let mut scalar_offset = 0;
    while offset < input.len() {
        let Scalar { value, bytes } = from.scalar(&input[offset..]);
        let width = bytes.get();
        let value = match value {
            Some(value) => Some(value),
            None => match report.loss(Stage::Decode, offset, scalar_offset, width)? {
                LossPolicy::Replace => Some('\u{fffd}'),
                _ => None,
            },
        };
        if let Some(value) = value {
            let mut buffer = [0; 4];
            let count = match to.encode(value, &mut buffer) {
                Some(count) => count,
                None => match report.loss(Stage::Encode, offset, scalar_offset, width)? {
                    LossPolicy::Replace => to
                        .encode(to.replacement(), &mut buffer)
                        .expect("representable replacement"),
                    _ => 0,
                },
            };
            if output.len() + count > MAX_OUTPUT {
                return Err(
                    formal_work::resource("transcode output exceeds 4 MiB").offset(offset as u64)
                );
            }
            output.extend_from_slice(&buffer[..count]);
        }
        offset += width;
        scalar_offset += 1;
    }
    report.output_bytes = output.len();
    Ok(Transcoded { output, report })
}
