//! Deterministic bounded sequential execution with cooperative cancellation boundaries.
use super::{
    Error, ForensicReport, HexEvidence, Plan, SignatureEvidence, StringEvidence, Value,
    adapters::{Action, Arguments, Prepared},
    invalid,
};
use crate::{
    binary, ciphers, encoding,
    errors::{ErrorCode, OperationError},
    hashing, text,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
};
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct Execution {
    pub output: Value,
    pub intermediates: BTreeMap<usize, Value>,
    pub work_bytes_upper_bound: u64,
    /// Mandatory, bounded per-step evidence for masked transformations. Ordinary
    /// legacy executions keep their existing serialized shape when this is empty.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(default)]
    pub masked_audits: BTreeMap<usize, text::transform::Report>,
}
impl Prepared {
    /// Conservative output-size upper bounds guard allocation before algorithms.
    fn ceiling(&self, size: usize) -> Result<usize, Error> {
        if let Arguments::Masked(config) = &self.arguments {
            return super::masked::output_bound(config, size);
        }
        if matches!(self.adapter.action, Action::Base58CheckEncode)
            && size > encoding::base58check::MAX_PAYLOAD
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "Base58Check payload exceeds 1024 bytes",
            ));
        }
        if (matches!(self.adapter.action, Action::SemaphoreEncode)
            && size > crate::symbols::semaphore::MAX_SYMBOLS)
            || (matches!(self.adapter.action, Action::SemaphoreDecode)
                && size > 6 * crate::symbols::semaphore::MAX_SYMBOLS)
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "Semaphore adapter exceeds bounded symbolic input",
            ));
        }
        if (matches!(self.adapter.action, Action::HtmlAsset) && size > crate::web::MAX_HTML_BYTES)
            || (matches!(self.adapter.action, Action::HarAsset)
                && size > super::json::MAX_DOCUMENT_BYTES)
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "offline asset input exceeds its artifact budget",
            ));
        }
        if matches!(self.adapter.action, Action::TextSelect) && size > text::MAX_INPUT {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "text selection input exceeds 1 MiB",
            ));
        }
        if (matches!(self.adapter.action, Action::A1z26Encode) && size > text::MAX_INPUT)
            || (matches!(self.adapter.action, Action::A1z26Decode)
                && size > crate::symbols::a1z26::MAX_ENCODED)
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "A1Z26 pipeline input exceeds its text budget",
            ));
        }
        if matches!(
            self.adapter.action,
            Action::RotateLeft
                | Action::RotateRight
                | Action::XorExact
                | Action::AddWrapping
                | Action::SubWrapping
        ) && size > binary::transform::MAX_INPUT
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "binary input exceeds 16 MiB",
            ));
        }
        if let Arguments::Forensic {
            range,
            width,
            min_length,
            max_results,
        } = self.arguments
        {
            let (_, selected) = range
                .resolve(size as u64, super::MAX_VALUE_BYTES as u64)
                .map_err(Error::from_operation)?;
            let selected = selected as usize;
            return Ok(match self.adapter.action {
                Action::Base58CheckEncode => (size + 5) * 138 / 100 + 1,
                Action::HexInspect => 64 + selected * 8 + selected.div_ceil(width) * 160,
                Action::Strings => {
                    64 + selected + selected.div_ceil(min_length + 1).min(max_results) * 128
                }
                _ => return Err(invalid("inconsistent forensic adapter")),
            });
        }
        if matches!(
            self.adapter.action,
            Action::Base58Encode | Action::Base58Decode
        ) && size > 4096
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "Base58 pipeline adapters accept at most 4096 input bytes per step",
            ));
        }
        use encoding::rfc4648::{BYTE_LIMIT, TEXT_LIMIT};
        if matches!(
            self.adapter.action,
            Action::Base32Hex(true) | Action::Base64Url(true)
        ) && size > BYTE_LIMIT
            || matches!(
                self.adapter.action,
                Action::Base32Hex(false) | Action::Base64Url(false)
            ) && size > TEXT_LIMIT
            || matches!(self.adapter.action, Action::NoncryptoHash)
                && size > binary::transform::MAX_INPUT
        {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "binary representation input exceeds its pipeline bound",
            ));
        }
        if let Arguments::PackBitsExpected(expected) = self.arguments {
            if size > 1 << 20 {
                return Err(Error::new(
                    ErrorCode::ResourceLimit,
                    "PackBits pipeline input exceeds 1 MiB",
                ));
            }
            return Ok(if matches!(self.adapter.action, Action::PackBits(true)) {
                size + size.div_ceil(128)
            } else {
                let upper = (size / 2 * 128).min(16 << 20);
                expected.map_or(upper, |length| length.min(upper))
            });
        }
        if let Arguments::NoncryptoHash(options) = self.arguments {
            return Ok(options.hex_length());
        }
        Ok(match self.adapter.action {
            Action::Protocol => protocol_output_bound(self.adapter.id, size),
            Action::SemaphoreEncode => size * 6,
            Action::HtmlAsset | Action::HarAsset => size.min(crate::web::assets::MAX_ASSET_BYTES),
            Action::A1z26Encode => size * 3,
            Action::Base32Hex(true) => size.div_ceil(5) * 8,
            Action::Base32Hex(false) => (size / 8 * 5).min(BYTE_LIMIT),
            Action::Base64Url(true) => size.div_ceil(3) * 4,
            Action::Base64Url(false) => (size * 6 / 8).min(BYTE_LIMIT),
            Action::Base32Encode => size.div_ceil(5) * 8,
            Action::Base32Decode => size / 8 * 5,
            Action::Base64Encode => size.div_ceil(3) * 4,
            Action::Base64Decode => size / 4 * 3,
            Action::HexEncode => size * 2,
            Action::HexDecode => size / 2,
            Action::Base58Encode => size * 2,
            Action::Crc32 => 8,
            Action::Sha256 => 64,
            Action::Keccak256 => 64,
            Action::Ripemd160 => 40,
            Action::Sha512 => 128,
            Action::Compress => binary::compression::encoded_bound(size),
            Action::Decompress => binary::compression::decoded_bound(size),
            Action::JsonEscapeEncode | Action::HtmlEntityEncode => size * 6,
            Action::HtmlEntityDecode => size * 2,
            Action::Utf16Encode => size * 2 + 2,
            Action::Utf16Decode => size.div_ceil(2) * 3,
            Action::Digest(profile) => profile.hex_length(),
            Action::ByteText(profile, encode) => {
                let limit = if encode {
                    profile.byte_limit()
                } else {
                    profile.text_limit()
                };
                if size > limit {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "byte encoding exceeds its input bound",
                    ));
                }
                if encode {
                    profile.max_encoded(size)
                } else {
                    size.min(profile.byte_limit())
                }
            }

            Action::Sha1 => 40,
            Action::Md5 => 32,
            Action::Crc32c => 8,
            Action::Crc16Ibm3740 => 4,
            Action::Signatures => 8192,
            _ => size,
        })
    }
    fn apply(
        &self,
        value: Value,
    ) -> Result<(Value, Option<text::transform::Report>), OperationError> {
        if let (Arguments::Masked(config), Value::Text { data }) = (&self.arguments, &value) {
            let report = text::transform::masked(data, config)?;
            return Ok((
                Value::Text {
                    data: report.final_text.clone(),
                },
                Some(report),
            ));
        }
        let legacy = |e: crate::Error| {
            OperationError::new(e.code(), e.to_string())
                .operation(e.operation_id())
                .caused_by(e)
        };
        let bytes = |data| Value::Bytes { data };
        let text = |data| Value::Text { data };
        let output = match (self.adapter.action, value, &self.arguments) {
            (Action::Protocol, source, Arguments::Protocol(parameters)) => {
                invoke_protocol(self.adapter.id, source, parameters)?
            }
            (Action::SemaphoreEncode, Value::Text { data }, _) => {
                text(crate::symbols::semaphore::encode(&data)?)
            }
            (Action::SemaphoreDecode, Value::Text { data }, _) => {
                text(crate::symbols::semaphore::decode(&data)?)
            }
            (Action::HtmlAsset, Value::Text { data }, Arguments::WebAsset { index, selector }) => {
                crate::web::assets::html(&data, *index, *selector)?.into_value()
            }
            (Action::HarAsset, Value::Text { data }, Arguments::WebAsset { index, .. }) => {
                crate::web::assets::har(&data, *index)?.into_value()
            }
            (
                Action::RotateLeft,
                Value::Bytes { data },
                Arguments::Rotation { count, unit_bytes },
            ) => bytes(binary::transform::rotate_left(&data, *count, *unit_bytes)?),
            (
                Action::RotateRight,
                Value::Bytes { data },
                Arguments::Rotation { count, unit_bytes },
            ) => bytes(binary::transform::rotate_right(&data, *count, *unit_bytes)?),
            (Action::XorExact, Value::Bytes { data }, Arguments::Bytes(key)) => {
                bytes(binary::transform::xor_exact(&data, key)?)
            }
            (Action::AddWrapping, Value::Bytes { data }, Arguments::Paired { key, unit_bytes }) => {
                bytes(binary::transform::add_wrapping(&data, key, *unit_bytes)?)
            }
            (Action::SubWrapping, Value::Bytes { data }, Arguments::Paired { key, unit_bytes }) => {
                bytes(binary::transform::sub_wrapping(&data, key, *unit_bytes)?)
            }
            (Action::And, Value::Bytes { data }, Arguments::Bytes(key)) => {
                bytes(binary::transform::and(&data, key)?)
            }
            (Action::Or, Value::Bytes { data }, Arguments::Bytes(key)) => {
                bytes(binary::transform::or(&data, key)?)
            }
            (Action::Not, Value::Bytes { data }, _) => bytes(binary::transform::not(&data)?),
            (Action::ReverseBytes, Value::Bytes { data }, _) => {
                bytes(binary::transform::reverse(&data)?)
            }
            (Action::ShiftLeft, Value::Bytes { data }, Arguments::Units { bits, unit_bytes }) => {
                bytes(binary::transform::shift_left(&data, *bits, *unit_bytes)?)
            }
            (Action::ShiftRight, Value::Bytes { data }, Arguments::Units { bits, unit_bytes }) => {
                bytes(binary::transform::shift_right(&data, *bits, *unit_bytes)?)
            }
            (Action::ReverseBits, Value::Bytes { data }, Arguments::Units { unit_bytes, .. }) => {
                bytes(binary::transform::reverse_bits(&data, *unit_bytes)?)
            }
            (Action::SwapEndian, Value::Bytes { data }, Arguments::Units { unit_bytes, .. }) => {
                bytes(binary::transform::swap_endian(&data, *unit_bytes)?)
            }
            (Action::TextSelect, Value::Text { data }, Arguments::Selector(selector)) => {
                text(crate::text::selection::select(&data, *selector)?)
            }
            (Action::A1z26Encode, Value::Text { data }, _) => {
                text(crate::symbols::a1z26::encode(&data)?)
            }
            (Action::A1z26Decode, Value::Text { data }, _) => {
                text(crate::symbols::a1z26::decode(&data)?)
            }
            (Action::Signatures, Value::Bytes { data }, _) => Value::ForensicReport {
                data: ForensicReport::Signatures {
                    matches: crate::forensics::signatures::detect(&data)
                        .into_iter()
                        .map(|r| SignatureEvidence {
                            format: r.format.into(),
                            mime: r.mime.into(),
                            offset: r.offset,
                            evidence_hex: r.evidence_hex,
                            rule: r.rule.into(),
                        })
                        .collect(),
                },
            },
            (
                Action::HexInspect,
                Value::Bytes { data },
                Arguments::Forensic { range, width, .. },
            ) => {
                let rows = crate::forensics::ranges::hex_rows(
                    &mut std::io::Cursor::new(data),
                    *range,
                    *width,
                )?;
                Value::ForensicReport {
                    data: ForensicReport::Hex {
                        rows: rows
                            .into_iter()
                            .map(|r| HexEvidence {
                                offset: r.offset,
                                bytes: r.bytes,
                                hex: r.hex,
                                ascii: r.ascii,
                            })
                            .collect(),
                    },
                }
            }
            (
                Action::Strings,
                Value::Bytes { data },
                Arguments::Forensic {
                    range,
                    min_length,
                    max_results,
                    ..
                },
            ) => {
                let result = crate::forensics::ranges::strings(
                    &mut std::io::Cursor::new(data),
                    *range,
                    *min_length,
                    *max_results,
                )?;
                Value::ForensicReport {
                    data: ForensicReport::Strings {
                        strings: result
                            .strings
                            .into_iter()
                            .map(|r| StringEvidence {
                                offset: r.offset,
                                length: r.length,
                                text: r.text,
                            })
                            .collect(),
                        scanned_bytes: result.scanned_bytes,
                        complete: result.complete,
                    },
                }
            }
            (Action::Base58CheckEncode, Value::Bytes { data }, Arguments::Version(version)) => {
                text(encoding::base58check::encode(*version, &data)?)
            }
            (Action::NoncryptoHash, Value::Bytes { data }, Arguments::NoncryptoHash(options)) => {
                text(hashing::fingerprints::noncrypto(&data, *options)?.hex)
            }
            (Action::Base32Hex(true), Value::Bytes { data }, _) => {
                text(encoding::rfc4648::encode_base32hex(&data)?)
            }
            (Action::Base32Hex(false), Value::Text { data }, _) => {
                bytes(encoding::rfc4648::decode_base32hex(&data)?)
            }
            (Action::Base64Url(true), Value::Bytes { data }, Arguments::Base64Url(options)) => {
                text(encoding::rfc4648::encode_base64url(&data, *options)?)
            }
            (Action::Base64Url(false), Value::Text { data }, Arguments::Base64Url(options)) => {
                bytes(encoding::rfc4648::decode_base64url(&data, *options)?)
            }
            (Action::Base32Encode, Value::Bytes { data }, _) => {
                text(encoding::base32_encode(&data))
            }
            (Action::Base58Encode, Value::Bytes { data }, _) => {
                text(encoding::base58_encode(&data))
            }
            (Action::Base64Encode, Value::Bytes { data }, _) => {
                text(encoding::base64_encode(&data))
            }
            (Action::HexEncode, Value::Bytes { data }, _) => text(encoding::hex_encode(&data)),
            (Action::Base32Decode, Value::Text { data }, _) => {
                bytes(encoding::base32_decode(&data).map_err(legacy)?)
            }
            (Action::Base58Decode, Value::Text { data }, _) => {
                bytes(encoding::base58_decode(&data).map_err(legacy)?)
            }
            (Action::Base64Decode, Value::Text { data }, _) => {
                bytes(encoding::base64_decode(&data).map_err(legacy)?)
            }
            (Action::HexDecode, Value::Text { data }, _) => {
                bytes(encoding::hex_decode(&data).map_err(legacy)?)
            }
            (Action::CaesarEncode, Value::Text { data }, Arguments::Shift(shift)) => {
                text(ciphers::caesar_encode(&data, *shift))
            }
            (Action::CaesarDecode, Value::Text { data }, Arguments::Shift(shift)) => {
                text(ciphers::caesar_decode(&data, *shift))
            }
            (Action::Rot13, Value::Text { data }, _) => text(ciphers::rot13(&data)),
            (Action::Atbash, Value::Text { data }, _) => text(ciphers::atbash(&data)?),
            (Action::VigenereEncode, Value::Text { data }, Arguments::Key(key)) => {
                text(ciphers::vigenere_encode(&data, key)?)
            }
            (Action::VigenereDecode, Value::Text { data }, Arguments::Key(key)) => {
                text(ciphers::vigenere_decode(&data, key)?)
            }
            (Action::Beaufort, Value::Text { data }, Arguments::Key(key)) => {
                text(ciphers::beaufort(&data, key)?)
            }
            (Action::AffineEncode, Value::Text { data }, Arguments::Affine(a, b)) => {
                text(ciphers::affine_encode(&data, *a, *b)?)
            }
            (Action::AffineDecode, Value::Text { data }, Arguments::Affine(a, b)) => {
                text(ciphers::affine_decode(&data, *a, *b)?)
            }
            (Action::Keccak256, Value::Bytes { data }, _) => text(hashing::keccak256(&data)?),
            (Action::Ripemd160, Value::Bytes { data }, _) => text(hashing::ripemd160(&data)?),
            (Action::Crc32, Value::Bytes { data }, _) => text(hashing::crc32(&data)),
            (Action::Sha512, Value::Bytes { data }, _) => text(hashing::sha512(&data)),
            (
                Action::PackBits(encode),
                Value::Bytes { data },
                Arguments::PackBitsExpected(expected),
            ) => bytes(if encode {
                binary::compression::packbits::encode(&data)?
            } else {
                binary::compression::packbits::decode(&data, *expected)?
            }),
            (Action::Compress, Value::Bytes { data }, Arguments::Compression(profile, level)) => {
                bytes(binary::compression::compress(
                    &data,
                    binary::compression::EncodeSettings {
                        profile: *profile,
                        level: *level,
                    },
                )?)
            }
            (Action::Decompress, Value::Bytes { data }, Arguments::Compression(profile, _)) => {
                bytes(binary::compression::decompress(
                    &data,
                    binary::compression::DecodeSettings { profile: *profile },
                )?)
            }
            (Action::AsciiEncode, Value::Text { data }, _) => {
                bytes(text::representation::ascii_encode(&data)?)
            }
            (Action::AsciiDecode, Value::Bytes { data }, _) => {
                text(text::representation::ascii_decode(&data)?)
            }
            (Action::Utf16Encode, Value::Text { data }, Arguments::Utf16(settings)) => {
                bytes(text::representation::utf16_encode(&data, *settings)?)
            }
            (Action::Utf16Decode, Value::Bytes { data }, Arguments::Utf16(settings)) => {
                text(text::representation::utf16_decode(&data, *settings)?)
            }
            (Action::JsonEscapeEncode, Value::Text { data }, Arguments::AsciiOnly(ascii_only)) => {
                text(text::representation::json_escape_encode(
                    &data,
                    *ascii_only,
                )?)
            }
            (Action::JsonEscapeDecode, Value::Text { data }, _) => {
                text(text::representation::json_escape_decode(&data)?)
            }
            (Action::HtmlEntityEncode, Value::Text { data }, _) => {
                text(text::representation::html_entity_encode(&data)?)
            }
            (Action::HtmlEntityDecode, Value::Text { data }, _) => {
                text(text::representation::html_entity_decode(&data)?)
            }
            (Action::ByteText(profile, true), Value::Bytes { data }, _) => {
                text(profile.encode(&data)?)
            }
            (Action::ByteText(profile, false), Value::Text { data }, _) => {
                bytes(profile.decode(&data)?)
            }
            (Action::Digest(profile), Value::Bytes { data }, _) => text(profile.digest(&data)?),
            (Action::Sha1, Value::Bytes { data }, _) => text(hashing::sha1(&data)),
            (Action::Md5, Value::Bytes { data }, _) => text(hashing::md5(&data)),
            (Action::Crc32c, Value::Bytes { data }, _) => text(hashing::crc32c(&data)),
            (Action::Crc16Ibm3740, Value::Bytes { data }, _) => text(hashing::crc16_ibm3740(&data)),
            (Action::Sha256, Value::Bytes { data }, _) => text(hashing::sha256(&data)),
            (Action::Xor, Value::Bytes { data }, Arguments::Bytes(key)) => {
                bytes(binary::xor(&data, key).map_err(legacy)?)
            }
            (Action::Utf8Encode, Value::Text { data }, _) => bytes(text::to_utf8(&data)?),
            (Action::Utf8Decode, Value::Bytes { data }, _) => text(text::from_utf8(&data)?),
            _ => {
                return Err(OperationError::new(
                    ErrorCode::InvalidInput,
                    "validated adapter/value contract is inconsistent",
                ));
            }
        };
        Ok((output, None))
    }
}
impl Plan {
    /// Validate actual input, capture selections and conservative size/work bounds
    /// for every step before executing any algorithm. Core direct APIs are unchanged.
    /// Cancellation is checked at entry and before/after each bounded operation;
    /// an operation already running is not preempted. No wall-clock timeout is claimed.
    pub fn execute(
        &self,
        input: Value,
        capture: &[usize],
        cancel: Option<&AtomicBool>,
    ) -> Result<Execution, Error> {
        let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
        if cancelled() {
            return Err(Error::new(
                ErrorCode::Cancelled,
                "pipeline cancelled before execution",
            ));
        }
        if input.kind() != self.input {
            return Err(
                invalid("input value does not match the validated plan type").parameter("input"),
            );
        }
        input.validate(self.limits.max_value_bytes)?;
        if capture.len() > self.steps.len()
            || capture
                .iter()
                .enumerate()
                .any(|(i, s)| *s >= self.steps.len() || capture[..i].contains(s))
        {
            return Err(invalid(
                "capture indexes must be unique, zero-based and present in the plan",
            )
            .parameter("capture"));
        }
        let mut size = input.size();
        let mut work = size as u64;
        let mut retained = 0usize;
        for (index, step) in self.steps.iter().enumerate() {
            let result = (|| {
                let output = step.ceiling(size)?;
                if output > self.limits.max_value_bytes {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "conservative intermediate/output bound exceeds value budget",
                    ));
                }
                work = work
                    .checked_add(size as u64 + output as u64)
                    .ok_or_else(|| {
                        Error::new(ErrorCode::ResourceLimit, "work-byte count overflows")
                    })?;
                if let Arguments::Masked(config) = &step.arguments {
                    work = work
                        .checked_add(super::masked::work_bound(config, size)?)
                        .ok_or_else(|| {
                            Error::new(ErrorCode::ResourceLimit, "masked work-byte count overflows")
                        })?;
                    retained = retained
                        .checked_add(super::masked::audit_bound(config, size)?)
                        .ok_or_else(|| {
                            Error::new(ErrorCode::ResourceLimit, "audit byte count overflows")
                        })?;
                }
                if matches!(step.adapter.action, Action::Base58CheckEncode) {
                    // The codec cap precedes this checked, conservative quadratic charge.
                    work += (size as u64 + 5).pow(2);
                }
                if matches!(step.adapter.action, Action::Protocol) {
                    work += protocol_work_bound(step.adapter.id, size);
                }
                if work > self.limits.max_work_bytes {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "conservative execution work-byte budget exceeded",
                    ));
                }
                if capture.contains(&index) {
                    retained = retained.checked_add(output).ok_or_else(|| {
                        Error::new(ErrorCode::ResourceLimit, "capture byte count overflows")
                    })?;
                }
                if retained > self.limits.max_capture_bytes {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "conservative intermediate-capture budget exceeded",
                    ));
                }
                size = output;
                Ok(())
            })();
            result.map_err(|e: Error| e.at(index, Some(step.adapter.id)))?;
        }
        if work > self.limits.max_work_bytes {
            return Err(Error::new(
                ErrorCode::ResourceLimit,
                "input exceeds execution work-byte budget",
            ));
        }
        let mut output = input;
        let mut intermediates = BTreeMap::new();
        let mut masked_audits = BTreeMap::new();
        let mut audit_bytes = 0usize;
        for (index, step) in self.steps.iter().enumerate() {
            if cancelled() {
                return Err(Error::new(
                    ErrorCode::Cancelled,
                    "pipeline cancelled at operation boundary",
                )
                .at(index, Some(step.adapter.id)));
            }
            let (next, audit) = step
                .apply(output)
                .map_err(|e| Error::from_operation(e).at(index, Some(step.adapter.id)))?;
            output = next;
            if let Some(report) = audit {
                audit_bytes = audit_bytes
                    .checked_add(super::masked::audit_size(&report)?)
                    .ok_or_else(|| {
                        Error::new(ErrorCode::ResourceLimit, "audit byte count overflows")
                    })?;
                if audit_bytes > self.limits.max_capture_bytes {
                    return Err(Error::new(
                        ErrorCode::ResourceLimit,
                        "masked audit exceeds retention budget",
                    )
                    .at(index, Some(step.adapter.id)));
                }
                masked_audits.insert(index, report);
            }
            output
                .validate(self.limits.max_value_bytes)
                .map_err(|e| e.at(index, Some(step.adapter.id)))?;
            if cancelled() {
                return Err(Error::new(
                    ErrorCode::Cancelled,
                    "pipeline cancelled at operation boundary",
                )
                .at(index, Some(step.adapter.id)));
            }
            if capture.contains(&index) {
                intermediates.insert(index, output.clone());
            }
        }
        Ok(Execution {
            output,
            intermediates,
            work_bytes_upper_bound: work,
            masked_audits,
        })
    }
}

fn protocol_output_bound(operation: &str, size: usize) -> usize {
    match operation {
        "encoding.mime_base64.encode" => {
            let digits = size.div_ceil(3) * 4;
            digits + digits.div_ceil(76).saturating_sub(1) * 2
        }
        "encoding.quoted_printable.encode" => size * 4,
        "binary.slip.encode" => size * 2 + 2,
        "binary.cobs.encode" => size + size / 254 + 2,
        "encoding.punycode.encode" => size * 12 + 5,
        "encoding.punycode.decode" => size * 4,
        _ => size,
    }
}

fn protocol_work_bound(operation: &str, size: usize) -> u64 {
    // Charge the worst-case scalar scans and insertions allowed by the byte extent.
    let size = size as u64;
    match operation {
        "encoding.punycode.encode" => {
            let scalars = size.min(4096);
            (scalars * (2 * scalars.min(size / 2) + 32)).min(16 << 20)
        }
        "encoding.punycode.decode" => (size * (size.saturating_sub(1) / 2 + 33)).min(16 << 20),
        _ => size * 3,
    }
}

fn invoke_protocol(
    operation: &'static str,
    input: Value,
    parameters: &serde_json::Value,
) -> Result<Value, OperationError> {
    use crate::operations::execution::{self, Budget, InvocationError};
    let failed = || {
        OperationError::new(ErrorCode::InvalidInput, "invalid protocol pipeline data")
            .operation(operation)
    };
    let (encoded, is_text) = match input {
        Value::Bytes { data } => (
            serde_json::json!({"base64":encoding::base64_encode(&data)}),
            false,
        ),
        Value::Text { data } => (serde_json::json!(data), true),
        _ => return Err(failed()),
    };
    let budget = Budget {
        input_bytes: super::MAX_VALUE_BYTES + super::MAX_PARAMETER_BYTES,
        output_bytes: super::MAX_VALUE_BYTES,
        ..Budget::default()
    };
    let output = execution::invoke(
        operation,
        1,
        &serde_json::json!({"input":encoded}),
        parameters,
        budget,
    )
    .map_err(|error| match error {
        InvocationError::Operation(error) => error,
        InvocationError::Code(_) => failed(),
    })?;
    if is_text {
        let text = output["output"].as_str().ok_or_else(failed)?;
        Ok(Value::Text { data: text.into() })
    } else {
        let encoded = output["output"]["base64"].as_str().ok_or_else(failed)?;
        Ok(Value::Bytes {
            data: encoding::base64_decode(encoded).map_err(|_| failed())?,
        })
    }
}
