//! Tokenized original PETSCII, ATASCII and high-bit Apple II monitor text.
use super::layout::{bound, invalid, resource};
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const MAX_BYTES: usize = 65536;

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    PetsciiUpperGraphics,
    PetsciiLowerUpper,
    Atascii,
    AppleIiText,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Control,
    Graphic,
    Shift,
    Raw,
    Inverse,
    Flashing,
}

#[derive(PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Token {
    pub byte: u8,
    pub kind: Kind,
    /// Bit 0 is the source high bit, bit 1 the PETSCII lower/upper set, bit 2 reverse video.
    #[schemars(range(max = 7))]
    pub flags: u8,
}

#[derive(Default)]
struct State {
    lower: bool,
    reverse: bool,
}

impl Profile {
    const fn state(self) -> State {
        State {
            lower: matches!(self, Self::PetsciiLowerUpper),
            reverse: false,
        }
    }

    fn classify(self, byte: u8, state: &mut State) -> (Token, Option<char>) {
        let (kind, scalar) = match self {
            Self::PetsciiUpperGraphics | Self::PetsciiLowerUpper => petscii(byte, state),
            Self::Atascii => atascii(byte),
            Self::AppleIiText => apple(byte),
        };
        let inverse = matches!(self, Self::AppleIiText) && kind == Kind::Inverse;
        let flags = (byte >> 7)
            | (u8::from(state.lower) << 1)
            | (u8::from(state.reverse || inverse) << 2)
            | (u8::from(matches!(self, Self::Atascii) && byte >= 128 && kind != Kind::Control)
                << 2);
        (Token { byte, kind, flags }, scalar)
    }
}

fn petscii(byte: u8, state: &mut State) -> (Kind, Option<char>) {
    match byte {
        0x0e => {
            state.lower = true;
            (Kind::Shift, None)
        }
        0x8e => {
            state.lower = false;
            (Kind::Shift, None)
        }
        0x12 => {
            state.reverse = true;
            (Kind::Control, None)
        }
        0x92 => {
            state.reverse = false;
            (Kind::Control, None)
        }
        0x0d => {
            state.reverse = false;
            (Kind::Control, Some('\n'))
        }
        0x05
        | 0x08
        | 0x09
        | 0x11
        | 0x13
        | 0x14
        | 0x1c..=0x1f
        | 0x81
        | 0x85..=0x8d
        | 0x90..=0x91
        | 0x93..=0x9f => (Kind::Control, None),
        0x20..=0x40 | 0x5b | 0x5d => (Kind::Text, Some(char::from(byte))),
        b'A'..=b'Z' => (
            Kind::Text,
            Some(char::from(if state.lower { byte + 32 } else { byte })),
        ),
        0x61..=0x7a | 0xc1..=0xda if state.lower => {
            (Kind::Text, Some(char::from((byte & 0x1f) + 0x40)))
        }
        0x5c | 0x5e..=0x7f | 0xa0..=0xff => (Kind::Graphic, None),
        _ => (Kind::Raw, None),
    }
}

fn atascii(byte: u8) -> (Kind, Option<char>) {
    match byte {
        0x9b => (Kind::Control, Some('\n')),
        0x1b..=0x1f | 0x7d..=0x7f | 0x9c..=0x9f | 0xfd..=0xff => (Kind::Control, None),
        _ => match byte & 0x7f {
            0x20..=0x5f | 0x61..=0x7a | 0x7c => (Kind::Text, Some(char::from(byte & 0x7f))),
            _ => (Kind::Graphic, None),
        },
    }
}

fn apple(byte: u8) -> (Kind, Option<char>) {
    match byte {
        0x8d => (Kind::Control, Some('\n')),
        0x80..=0x9f | 0xff => (Kind::Control, None),
        0xa0..=0xdf => (Kind::Text, Some(char::from(byte & 0x7f))),
        0xe0..=0xfe => (Kind::Text, Some(char::from((byte & 0x3f) | 0x20))),
        0..=0x3f => (Kind::Inverse, None),
        0x40..=0x7f => (Kind::Flashing, None),
    }
}

fn canonical(profile: Profile, ch: char) -> Option<u8> {
    let byte = u8::try_from(u32::from(ch)).ok()?;
    match (profile, ch) {
        (Profile::Atascii, '\n') => Some(0x9b),
        (Profile::AppleIiText, '\n') => Some(0x8d),
        (Profile::PetsciiUpperGraphics | Profile::PetsciiLowerUpper, '\n') => Some(0x0d),
        (Profile::PetsciiLowerUpper, 'a'..='z') => Some(byte - 32),
        (Profile::PetsciiLowerUpper, 'A'..='Z') => Some(byte + 128),
        (Profile::AppleIiText, ' '..='_') => Some(byte + 128),
        _ => (profile.classify(byte, &mut profile.state()).1 == Some(ch) && byte < 128)
            .then_some(byte),
    }
}

/// Return every source byte as a stateful token, and text when it has an exact canonical inverse.
pub fn decode(
    data: &[u8],
    profile: Profile,
) -> Result<(Vec<Token>, Option<String>), OperationError> {
    bound(data, MAX_BYTES)?;
    let mut state = profile.state();
    let mut text = Some(String::with_capacity(data.len()));
    let tokens = data
        .iter()
        .map(|&byte| {
            let (token, scalar) = profile.classify(byte, &mut state);
            if let Some(ch) = scalar.filter(|&ch| canonical(profile, ch) == Some(byte)) {
                if let Some(text) = &mut text {
                    text.push(ch);
                }
            } else {
                text = None;
            }
            token
        })
        .collect();
    Ok((tokens, text))
}

/// Encode an exact text subset of the selected reset state.
pub fn encode(text: &str, profile: Profile) -> Result<Vec<u8>, OperationError> {
    bound(text.as_bytes(), MAX_BYTES)?;
    text.char_indices()
        .map(|(offset, ch)| {
            canonical(profile, ch).ok_or_else(|| {
                invalid(
                    offset,
                    "character has no canonical byte in the selected profile",
                )
            })
        })
        .collect()
}

/// Encode tokens while validating their classification and mode evidence.
pub fn encode_tokens(tokens: &[Token], profile: Profile) -> Result<Vec<u8>, OperationError> {
    if tokens.len() > MAX_BYTES {
        return Err(resource("historical text exceeds 65536 tokens"));
    }
    let mut state = profile.state();
    tokens
        .iter()
        .enumerate()
        .map(|(offset, token)| {
            if profile.classify(token.byte, &mut state).0 != *token {
                return Err(invalid(
                    offset,
                    "token classification disagrees with the profile state",
                ));
            }
            Ok(token.byte)
        })
        .collect()
}
