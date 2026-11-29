//! Base32, Bitcoin Base58, Base64, and hexadecimal without implicit text conversion.
//!
//! These encodings are reversible. Decoding restores the original bytes:
//! ```
//! # fn main() -> Result<(), cube_core::Error> {
//! use cube_core::encoding::{hex_decode, hex_encode};
//! let bytes = [0, 128, 255];
//! assert_eq!(hex_decode(&hex_encode(&bytes))?, bytes);
//! # Ok(())
//! # }
//! ```

use base64::{Engine as _, engine::general_purpose::STANDARD};
use data_encoding::BASE32;

use crate::Error;
pub mod base58check;
pub mod byte_text;
pub mod code_page;
pub mod conversion;
mod execution;
pub mod ita2;
pub mod rfc4648;

pub(crate) fn serialize_hex<S: serde::Serializer>(
    data: &[u8],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&hex_encode(data))
}

/// Encode bytes as RFC 4648 standard Base32 using uppercase A–Z and digits 2–7.
///
/// Padding (`=`) is added when the input length is not a multiple of five bytes.
/// Decoding the result restores the original bytes.
///
/// ```
/// assert_eq!(cube_core::encoding::base32_encode(b"foo"), "MZXW6===");
/// ```
pub fn base32_encode(input: &[u8]) -> String {
    BASE32.encode(input)
}

/// Decode canonical, padded RFC 4648 standard Base32 into bytes.
///
/// # Errors
/// Returns [`Error::InvalidBase32`] for lowercase letters, whitespace, invalid
/// alphabet characters, missing or incorrect padding, or nonzero unused trailing
/// bits. Input is not normalized. Empty input decodes to empty bytes.
///
/// ```
/// # fn main() -> Result<(), cube_core::Error> {
/// assert_eq!(cube_core::encoding::base32_decode("AD7Q====")?, [0, 255]);
/// # Ok(())
/// # }
/// ```
pub fn base32_decode(input: &str) -> Result<Vec<u8>, Error> {
    strict_base32(input, &BASE32).map_err(Error::InvalidBase32)
}

fn strict_base32(
    input: &str,
    encoding: &data_encoding::Encoding,
) -> Result<Vec<u8>, data_encoding::DecodeError> {
    // The codec accepts concatenated padded blocks; canonical input pads only the final block.
    if let Some(position) = input.find('=')
        && position < input.len().saturating_sub(8)
    {
        return Err(data_encoding::DecodeError {
            position,
            kind: data_encoding::DecodeKind::Padding,
        });
    }
    encoding.decode(input.as_bytes())
}

/// Encode bytes using the case-sensitive Bitcoin Base58 alphabet:
/// `123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz`.
///
/// Each leading zero byte becomes a leading `1`; empty input produces empty text.
/// Decoding restores the original bytes. No padding or Base58Check checksum is added.
///
/// ```
/// assert_eq!(cube_core::encoding::base58_encode(b"Hello World"), "JxF12TrwUP45BMd");
/// assert_eq!(cube_core::encoding::base58_encode(&[0, 0, 1]), "112");
/// ```
pub fn base58_encode(input: &[u8]) -> String {
    bs58::encode(input)
        .with_alphabet(bs58::Alphabet::BITCOIN)
        .into_string()
}

/// Decode case-sensitive Bitcoin Base58 into the original bytes.
///
/// Every leading `1` restores one leading zero byte; empty text produces empty
/// bytes. Input is not trimmed or normalized. No Base58Check checksum is verified.
///
/// # Errors
/// Returns [`Error::InvalidBase58`] for whitespace, non-ASCII input, or characters
/// outside the Bitcoin alphabet, including `0`, `O`, `I`, and `l`.
///
/// ```
/// # fn main() -> Result<(), cube_core::Error> {
/// assert_eq!(cube_core::encoding::base58_decode("15Q")?, [0, 255]);
/// # Ok(())
/// # }
/// ```
pub fn base58_decode(input: &str) -> Result<Vec<u8>, Error> {
    bs58::decode(input)
        .with_alphabet(bs58::Alphabet::BITCOIN)
        .into_vec()
        .map_err(Error::InvalidBase58)
}

/// Encode bytes as padded RFC 4648 standard Base64.
///
/// ```
/// assert_eq!(cube_core::encoding::base64_encode(b"Hello"), "SGVsbG8=");
/// ```
pub fn base64_encode(input: &[u8]) -> String {
    STANDARD.encode(input)
}

/// Decode canonical, padded RFC 4648 standard Base64 into bytes.
///
/// # Errors
/// Returns [`Error::InvalidBase64`] for invalid alphabet, padding, or trailing bits.
/// Whitespace and the URL-safe alphabet are not accepted.
///
/// ```
/// # fn main() -> Result<(), cube_core::Error> {
/// assert_eq!(cube_core::encoding::base64_decode("AP8=")?, [0, 255]);
/// # Ok(())
/// # }
/// ```
pub fn base64_decode(input: &str) -> Result<Vec<u8>, Error> {
    STANDARD.decode(input).map_err(Error::InvalidBase64)
}

/// Encode bytes as lowercase hexadecimal digits, without a prefix.
pub fn hex_encode(input: &[u8]) -> String {
    hex::encode(input)
}

/// Decode an even number of ASCII hexadecimal digits, accepting either case.
///
/// # Errors
/// Returns [`Error::InvalidHex`] for odd length or invalid digits. Prefixes and
/// whitespace are not accepted.
pub fn hex_decode(input: &str) -> Result<Vec<u8>, Error> {
    hex::decode(input).map_err(Error::InvalidHex)
}

/// Static metadata for operations implemented in this module.
const PROFILED: [crate::operations::metadata::Entry; 8] = [
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base32.encode",
            category: "encoding",
            description: "Encode base32 with strict documented alphabet rules.",
            input_type: "bytes",
            output_type: "text",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "encode base32",
            example: "cube encode base32 --text foo",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base32",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "RFC 4648 uppercase standard alphabet and canonical padding; no whitespace tolerance.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base32_encode",
                python_api: "base32_encode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base58.encode",
            category: "encoding",
            description: "Encode base58 with strict documented alphabet rules.",
            input_type: "bytes",
            output_type: "text",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "encode base58",
            example: "cube encode base58 --text foo",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Bitcoin Base58",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "Bitcoin alphabet; preserve leading zero bytes, reject whitespace/nonalphabet symbols.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base58_encode",
                python_api: "base58_encode",
                references: &["https://docs.rs/bs58/0.5.1/bs58/alphabet/struct.Alphabet.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base64.encode",
            category: "encoding",
            description: "Encode base64 with strict documented alphabet rules.",
            input_type: "bytes",
            output_type: "text",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "encode base64",
            example: "cube encode base64 --text foo",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base64",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "RFC 4648 standard alphabet with canonical padding; no whitespace tolerance.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base64_encode",
                python_api: "base64_encode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.hex.encode",
            category: "encoding",
            description: "Encode hex with strict documented alphabet rules.",
            input_type: "bytes",
            output_type: "text",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "encode hex",
            example: "cube encode hex --text foo",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base16",
                family: "base_encodings",
                aliases: &[crate::operations::metadata::Alias {
                    name: "Hex",
                    usage: "Existing exact Base16 byte codec.",
                }],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "Hex digits, case-insensitive decode, lowercase encode; even digit count, no prefix or whitespace.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::hex_encode",
                python_api: "hex_encode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base32.decode",
            category: "encoding",
            description: "Decode base32 with strict documented alphabet rules.",
            input_type: "text",
            output_type: "bytes",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "decode base32",
            example: "cube decode base32 --text MZXW6===",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base32",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "RFC 4648 uppercase standard alphabet and canonical padding; no whitespace tolerance.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base32_decode",
                python_api: "base32_decode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base58.decode",
            category: "encoding",
            description: "Decode base58 with strict documented alphabet rules.",
            input_type: "text",
            output_type: "bytes",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "decode base58",
            example: "cube decode base58 --text bQbp",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Bitcoin Base58",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "Bitcoin alphabet; preserve leading zero bytes, reject whitespace/nonalphabet symbols.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base58_decode",
                python_api: "base58_decode",
                references: &["https://docs.rs/bs58/0.5.1/bs58/alphabet/struct.Alphabet.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.base64.decode",
            category: "encoding",
            description: "Decode base64 with strict documented alphabet rules.",
            input_type: "text",
            output_type: "bytes",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "decode base64",
            example: "cube decode base64 --text Zm9v",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base64",
                family: "base_encodings",
                aliases: &[],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "RFC 4648 standard alphabet with canonical padding; no whitespace tolerance.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::base64_decode",
                python_api: "base64_decode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
    {
        const DECLARATION: crate::operations::Descriptor = crate::operations::Descriptor {
            id: "encoding.hex.decode",
            category: "encoding",
            description: "Decode hex with strict documented alphabet rules.",
            input_type: "text",
            output_type: "bytes",
            parameters: &[],
            deterministic: true,
            reversible: Some(true),
            command: "decode hex",
            example: "cube decode hex --text 666f6f",
        };
        crate::operations::metadata::Entry {
            descriptor: DECLARATION,
            metadata: Some(crate::operations::metadata::Metadata {
                schema_version: 1,
                canonical_name: "Base16",
                family: "base_encodings",
                aliases: &[crate::operations::metadata::Alias {
                    name: "Hex",
                    usage: "Existing exact Base16 byte codec.",
                }],
                security: crate::operations::metadata::Security {
                    classification: crate::operations::metadata::Classification::Encoding,
                    limitations: "Representation only; encoding and corruption checks do not provide secrecy or authenticity.",
                    private_input: false,
                    private_output: false,
                    sensitive_parameters: &[],
                },
                profile: crate::operations::metadata::Profile {
                    variant: DECLARATION.description,
                    alphabet: "Hex digits, case-insensitive decode, lowercase encode; even digit count, no prefix or whitespace.",
                    key: "No key.",
                    key_advancement: "Not applicable.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "No enforced direct Rust/native-Python input or allocation/work budget; caller-sized processing. CLI input is also caller-sized. Output depends on exact input length and available storage/work; each codec retains its existing expansion and grammar. No hidden default input cap is promised.",
                rust_api: "cube_core::encoding::hex_decode",
                python_api: "hex_decode",
                references: &["https://www.rfc-editor.org/rfc/rfc4648.html"],
            }),
        }
    },
];
pub const OPERATIONS: &[crate::operations::Descriptor] =
    &crate::operations::metadata::descriptors(&PROFILED);
pub(crate) const MODULE: crate::operations::Module =
    crate::operations::Module::profiled(OPERATIONS, &PROFILED).with_executors(execution::ENTRIES);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base58_known_answers() -> Result<(), Error> {
        for (plain, encoded) in [("", ""), ("a", "2g"), ("Hello World", "JxF12TrwUP45BMd")] {
            assert_eq!(base58_encode(plain.as_bytes()), encoded);
            assert_eq!(base58_decode(encoded)?, plain.as_bytes());
        }
        assert_eq!(base58_decode("A")?, [9]);
        assert_eq!(base58_decode("a")?, [33]);
        Ok(())
    }

    #[test]
    fn base58_preserves_leading_zero_bytes() -> Result<(), Error> {
        for (bytes, encoded) in [
            (&[0][..], "1"),
            (&[0, 0, 0, 0][..], "1111"),
            (&[0, 0, 1][..], "112"),
            (&[0, 255][..], "15Q"),
            (&[255][..], "5Q"),
        ] {
            assert_eq!(base58_encode(bytes), encoded);
            assert_eq!(base58_decode(encoded)?, bytes);
        }
        Ok(())
    }

    #[test]
    fn rejects_invalid_base58_without_trimming() {
        for input in [
            "0",
            "O",
            "I",
            "l",
            "!",
            "2g=",
            "+",
            "/",
            "é",
            "世界",
            "🧊",
            " 2g",
            "2g ",
            "2 g",
            "2g\n",
            "\r2g",
            "2\tg",
            "\0",
            "2g\u{00a0}",
        ] {
            assert!(
                matches!(base58_decode(input), Err(Error::InvalidBase58(_))),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn base32_rfc4648_vectors() -> Result<(), Error> {
        for (plain, encoded) in [
            ("", ""),
            ("f", "MY======"),
            ("fo", "MZXQ===="),
            ("foo", "MZXW6==="),
            ("foob", "MZXW6YQ="),
            ("fooba", "MZXW6YTB"),
            ("foobar", "MZXW6YTBOI======"),
        ] {
            assert_eq!(base32_encode(plain.as_bytes()), encoded);
            assert_eq!(base32_decode(encoded)?, plain.as_bytes());
        }
        assert_eq!(base32_encode(&[0, 255]), "AD7Q====");
        assert_eq!(base32_decode("AD7Q====")?, [0, 255]);
        Ok(())
    }

    #[test]
    fn rejects_noncanonical_base32() {
        for input in [
            "mzxw6===",
            "MZxW6===",
            "!",
            "0A======",
            "1A======",
            "8A======",
            "9A======",
            "é",
            "世界",
            " MY======",
            "MY======\n",
            "MY=====\t",
            "MY",
            "MY=====",
            "MY=======",
            "=Y======",
            "MY=====A",
            "========",
            "A=======",
            "AAA=====",
            "AAAAAA==",
            "MZXW6YTB=",
            "MY======MY======",
            "MY======MZXW6YTB",
        ] {
            assert!(
                matches!(base32_decode(input), Err(Error::InvalidBase32(_))),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn rejects_nonzero_base32_trailing_bits_for_each_padding_length() {
        for input in [
            "MZ======",
            "MZXR====",
            "MZXW7===",
            "MZXW6YR=",
            "MZXW6YTBMZ======",
        ] {
            assert!(
                matches!(base32_decode(input), Err(Error::InvalidBase32(_))),
                "accepted {input:?}"
            );
        }
    }

    #[test]
    fn rfc4648_vectors() -> Result<(), Error> {
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(plain.as_bytes()), encoded);
            assert_eq!(base64_decode(encoded)?, plain.as_bytes());
        }
        Ok(())
    }

    #[test]
    fn rejects_noncanonical_base64() {
        for input in ["!", "Zg", "Zg=", "Zh==", "Zg===", "Zg==\n", "-_8=", "é"] {
            assert!(matches!(base64_decode(input), Err(Error::InvalidBase64(_))));
        }
    }

    #[test]
    fn hex_vectors() -> Result<(), Error> {
        assert_eq!(hex_encode(b"Hello"), "48656c6c6f");
        assert_eq!(hex_encode(&[0, 15, 255]), "000fff");
        assert_eq!(hex_decode("00aAFF")?, [0, 170, 255]);
        assert_eq!(hex_encode(b""), "");
        assert!(hex_decode("")?.is_empty());
        Ok(())
    }

    #[test]
    fn rejects_invalid_hex() {
        for input in ["0", "zz", "0x00", "00 ", "é", "\n"] {
            assert!(matches!(hex_decode(input), Err(Error::InvalidHex(_))));
        }
    }
}
