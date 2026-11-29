//! Explicit Base85 block-stream alphabets, including ZeroMQ RFC 32.
use super::MAX_BYTES;
use crate::{
    errors::{ErrorCode, OperationError},
    formal_work,
};

const Z85: &[u8; 85] =
    b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#";
const RFC1924: &[u8; 85] =
    b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!#$%&()*+-;<=>?@^_`{|}~";

#[derive(Clone, Copy)]
pub(super) enum Profile {
    Z85,
    Rfc1924Blocks,
}

impl Profile {
    const fn alphabet(self) -> &'static [u8; 85] {
        match self {
            Self::Z85 => Z85,
            Self::Rfc1924Blocks => RFC1924,
        }
    }

    fn digits(self, bytes: [u8; 4]) -> [u8; 5] {
        crate::encoding::byte_text::base85::encode_group(u32::from_be_bytes(bytes), self.alphabet())
    }

    pub(super) fn encode(self, bytes: &[u8]) -> Result<String, OperationError> {
        if matches!(self, Self::Z85) && !bytes.len().is_multiple_of(4) {
            return Err(formal_work::invalid("Z85 needs complete four-byte groups"));
        }
        let mut output = String::with_capacity(bytes.len().div_ceil(4) * 5);
        for chunk in bytes.chunks(4) {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            output.extend(
                self.digits(word)[..chunk.len() + 1]
                    .iter()
                    .copied()
                    .map(char::from),
            );
        }
        Ok(output)
    }

    pub(super) fn decode(self, text: &str) -> Result<Vec<u8>, OperationError> {
        let tail = text.len() % 5;
        let invalid = |offset, message| {
            OperationError::new(ErrorCode::InvalidInput, message).offset(offset as u64)
        };
        if tail == 1 || (tail != 0 && matches!(self, Self::Z85)) {
            return Err(invalid(text.len() - tail, "incomplete Base85 group"));
        }
        let length = (text.len() / 5) * 4 + tail.saturating_sub(1);
        if length > MAX_BYTES {
            return Err(formal_work::resource(
                "decoded Base85 exceeds the payload limit",
            ));
        }
        let mut lookup = [u8::MAX; 256];
        for (index, byte) in self.alphabet().iter().copied().enumerate() {
            lookup[usize::from(byte)] = index as u8;
        }
        let mut bytes = Vec::with_capacity(length);
        for (index, group) in text.as_bytes().chunks(5).enumerate() {
            let offset = index * 5;
            let mut word = 0u64;
            for (at, byte) in group.iter().copied().enumerate() {
                let digit = lookup[usize::from(byte)];
                if digit == u8::MAX {
                    return Err(invalid(
                        offset + at,
                        "digit outside the selected Base85 alphabet",
                    ));
                }
                word = word * 85 + u64::from(digit);
            }
            for _ in group.len()..5 {
                word = word * 85 + 84;
            }
            let mut word = u32::try_from(word)
                .map_err(|_| invalid(offset, "Base85 group exceeds 32 bits"))?
                .to_be_bytes();
            let count = group.len() - 1;
            word[count..].fill(0);
            if self.digits(word)[..group.len()] != *group {
                return Err(invalid(offset, "noncanonical Base85 tail"));
            }
            bytes.extend_from_slice(&word[..count]);
        }
        Ok(bytes)
    }
}
