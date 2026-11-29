//! Python boundary only: all algorithms and input validation live in cube-core.

use cube_core::{binary, ciphers, encoding, forensics, hashing, operations as catalog};
use pyo3::exceptions::{PyOSError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

mod aes_blocks;
mod age;
mod alphabet;
mod audio;
mod base58check;
mod binary_formats;
mod binaryops;
mod block_profiles;
mod blockchain;
mod boolean;
mod bounded_formats;
mod byte_text;
mod candidates;
mod combinations;
mod combinatorics;
mod composition;
mod constants;
mod cryptanalysis;
mod dh;
mod digital;
mod discrete_transport;
mod ecdh;
mod enigma;
mod esolang;
mod formal;
mod fpe;
mod fraction;
mod graph;
mod group_encryption;
mod headlines;
mod historical;
mod historical_public_key;
mod homomorphic;
mod ies;
mod image;
mod image_profiles;
mod investigation;
mod kdf;
mod key_wrap;
mod lattice_reference;
mod lexical;
mod mechanical;
mod ml_kem;
mod modern_aead;
mod modular;
mod mono;
mod multiset;
mod numbered_key;
mod numeric_analysis;
mod numeric_puzzles;
mod openssl;
mod pipeline;
mod poly;
mod probability;
mod puzzlecodes;
mod puzzles;
mod recipe;
mod representation;
mod rsa;
mod sequence;
mod signal_profiles;
mod sm2;
mod solresol;
mod stream;
mod structured_composition;
mod symbolic_alphabet;
mod text_profiles;
mod textops;
mod traversal;
mod unicode;
mod values;
mod video;
mod vigenere_keys;
mod web;
mod word;
mod word_codes;
mod xxtea;

fn invalid_input(error: cube_core::Error) -> PyErr {
    Python::attach(|py| {
        let exception = PyValueError::new_err(error.to_string());
        let code = error.code().as_str();
        for (name, value) in [("code", code), ("operation", error.operation_id())] {
            if let Err(error) = exception.value(py).setattr(name, value) {
                return error;
            }
        }
        for name in ["parameter", "offset"] {
            if let Err(error) = exception.value(py).setattr(name, py.None()) {
                return error;
            }
        }
        exception
    })
}

fn file_error(error: cube_core::errors::OperationError) -> PyErr {
    Python::attach(|py| {
        let exception = if error.code == cube_core::errors::ErrorCode::Io {
            PyOSError::new_err(error.to_string())
        } else {
            PyValueError::new_err(error.to_string())
        };
        let value = exception.value(py);
        if let Err(error) = (|| -> PyResult<()> {
            value.setattr("code", error.code.as_str())?;
            value.setattr("operation", error.operation)?;
            value.setattr("parameter", error.parameter)?;
            value.setattr("offset", error.offset)?;
            Ok(())
        })() {
            return error;
        }
        exception
    })
}

/// Identify signature candidates from exact header bytes; no format validation.
#[pyfunction]
fn file_signatures(py: Python<'_>, data: &[u8]) -> PyResult<Py<PyAny>> {
    structured(py, &serde_json::json!(forensics::signatures::detect(data)))
}

/// Inspect a regular file without EXIF disclosure; symlinks/devices are rejected.
#[pyfunction]
fn inspect_file(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Py<PyAny>> {
    let info = forensics::inspect::file_info(&path).map_err(file_error)?;
    structured(py, &serde_json::json!(info))
}

/// Scan bounded embedded signature candidates, retaining offsets and completeness.
#[pyfunction]
#[pyo3(signature = (path, *, offset=0, length=None, format=None, max_results=1000))]
fn scan_file(
    py: Python<'_>,
    path: std::path::PathBuf,
    offset: u64,
    length: Option<u64>,
    format: Option<&str>,
    max_results: usize,
) -> PyResult<Py<PyAny>> {
    let mut file = forensics::open_regular(&path).map_err(file_error)?;
    let result = forensics::signatures::scan(
        &mut file,
        forensics::ByteRange { offset, length },
        format,
        max_results,
    )
    .map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Return exactly one selected range as bytes, subject to the 16 MiB allocation cap.
#[pyfunction]
fn extract_bytes<'py>(
    py: Python<'py>,
    data: &[u8],
    offset: u64,
    length: u64,
) -> PyResult<Bound<'py, PyBytes>> {
    let result = forensics::read_range(
        &mut std::io::Cursor::new(data),
        forensics::ByteRange {
            offset,
            length: Some(length),
        },
    )
    .map_err(|e| file_error(e.operation("file.range.extract")))?;
    Ok(PyBytes::new(py, &result))
}

/// Stream selected bytes to a new file; existing files and all aliases are rejected.
#[pyfunction]
fn extract_file_range(
    source: std::path::PathBuf,
    destination: std::path::PathBuf,
    offset: u64,
    length: u64,
) -> PyResult<u64> {
    forensics::extract_range(&source, &destination, offset, length).map_err(file_error)
}

/// Return bounded hexadecimal rows with original bytes, offsets and ASCII previews.
#[pyfunction]
#[pyo3(signature = (path, *, offset=0, length=None, width=16))]
fn file_hex(
    py: Python<'_>,
    path: std::path::PathBuf,
    offset: u64,
    length: Option<u64>,
    width: usize,
) -> PyResult<Py<PyAny>> {
    let mut file = forensics::open_regular(&path).map_err(file_error)?;
    let length = Some(match length {
        Some(length) => length,
        None => file
            .metadata()
            .map_err(cube_core::errors::OperationError::io)
            .map_err(file_error)?
            .len()
            .saturating_sub(offset)
            .min(256),
    });
    let rows =
        forensics::ranges::hex_rows(&mut file, forensics::ByteRange { offset, length }, width)
            .map_err(file_error)?;
    let result = structured(py, &serde_json::json!(rows))?;
    for (item, row) in result.bind(py).try_iter()?.zip(&rows) {
        item?.set_item("bytes", PyBytes::new(py, &row.bytes))?;
    }
    Ok(result)
}

/// Extract ASCII runs; incomplete budget-limited results are flagged explicitly.
#[pyfunction]
#[pyo3(signature = (path, *, offset=0, length=None, min_length=4, max_results=1000))]
fn file_strings(
    py: Python<'_>,
    path: std::path::PathBuf,
    offset: u64,
    length: Option<u64>,
    min_length: usize,
    max_results: usize,
) -> PyResult<Py<PyAny>> {
    let mut file = forensics::open_regular(&path).map_err(file_error)?;
    let result = forensics::ranges::strings(
        &mut file,
        forensics::ByteRange { offset, length },
        min_length,
        max_results,
    )
    .map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Compare exact byte offsets; missing tail bytes are None rather than zero.
#[pyfunction]
#[pyo3(signature = (first, second, *, offset=0, length=None, max_results=1000))]
fn compare_files(
    py: Python<'_>,
    first: std::path::PathBuf,
    second: std::path::PathBuf,
    offset: u64,
    length: Option<u64>,
    max_results: usize,
) -> PyResult<Py<PyAny>> {
    let mut first = forensics::open_regular(&first).map_err(file_error)?;
    let mut second = forensics::open_regular(&second).map_err(file_error)?;
    let result = forensics::ranges::compare(
        &mut first,
        &mut second,
        forensics::ByteRange { offset, length },
        max_results,
    )
    .map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Explicit EXIF metadata from JPEG/TIFF bytes; no pixel decoding or network access.
#[pyfunction]
fn inspect_exif(py: Python<'_>, data: &[u8]) -> PyResult<Py<PyAny>> {
    let result = forensics::exif::inspect(data).map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Explicit bounded EXIF inspection of a regular JPEG/TIFF file.
#[pyfunction]
fn file_exif(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Py<PyAny>> {
    let result = forensics::exif::read(&mut forensics::open_regular(&path).map_err(file_error)?)
        .map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Detect trailing bytes after supported PNG/JPEG/GIF/ZIP framing; no pixel decoding.
#[pyfunction]
fn appended_data(py: Python<'_>, path: std::path::PathBuf) -> PyResult<Py<PyAny>> {
    let result =
        forensics::boundaries::inspect(&mut forensics::open_regular(&path).map_err(file_error)?)
            .map_err(file_error)?;
    structured(py, &serde_json::json!(result))
}

/// Validate one explicit ZIP origin; payloads are never decompressed or executed.
#[pyfunction]
#[pyo3(signature=(data, *, offset=0))]
fn validate_zip(py: Python<'_>, data: &[u8], offset: u64) -> PyResult<Py<PyAny>> {
    let report =
        forensics::zip::validate(&mut std::io::Cursor::new(data), offset).map_err(file_error)?;
    structured(py, &serde_json::json!(report))
}
#[pyfunction]
#[pyo3(signature=(path, *, offset=0))]
fn validate_zip_file(py: Python<'_>, path: std::path::PathBuf, offset: u64) -> PyResult<Py<PyAny>> {
    let report = forensics::zip::validate(
        &mut forensics::open_regular(&path).map_err(file_error)?,
        offset,
    )
    .map_err(file_error)?;
    structured(py, &serde_json::json!(report))
}

struct PythonWriter<'py>(Bound<'py, PyAny>);

/// Recover a selected range or revalidated candidate with explicit local output.
#[pyfunction]
#[pyo3(signature=(source, destination, offset, *, length=None, max_bytes=forensics::carving::DEFAULT_MAX_BYTES))]
fn carve_file(
    py: Python<'_>,
    source: std::path::PathBuf,
    destination: std::path::PathBuf,
    offset: u64,
    length: Option<u64>,
    max_bytes: u64,
) -> PyResult<Py<PyAny>> {
    let selection = length.map_or(
        forensics::carving::Selection::Candidate { offset },
        |length| forensics::carving::Selection::Range { offset, length },
    );
    let report = forensics::carving::carve(&source, &destination, selection, max_bytes)
        .map_err(file_error)?;
    structured(py, &serde_json::json!(report))
}
impl std::io::Write for PythonWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let result = self
            .0
            .call_method1("write", (PyBytes::new(self.0.py(), bytes),))
            .and_then(|r| r.extract::<usize>())
            .map_err(std::io::Error::other)?;
        if result > bytes.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "writer returned an invalid byte count",
            ));
        }
        Ok(result)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0
            .call_method0("flush")
            .map(|_| ())
            .map_err(std::io::Error::other)
    }
}

/// Stream up to 1 GiB to a caller-selected binary writer implementing write/flush.
#[pyfunction]
fn copy_file_range(
    source: std::path::PathBuf,
    writer: Bound<'_, PyAny>,
    offset: u64,
    length: u64,
) -> PyResult<u64> {
    let mut file = forensics::open_regular(&source).map_err(file_error)?;
    forensics::copy_range(&mut file, &mut PythonWriter(writer), offset, length).map_err(file_error)
}

// Only structured metadata crosses this JSON boundary. Algorithm byte results
// continue to use PyBytes directly; no Python algorithm implementation exists.
fn structured(py: Python<'_>, value: &serde_json::Value) -> PyResult<Py<PyAny>> {
    Ok(py
        .import("json")?
        .call_method1("loads", (value.to_string(),))?
        .unbind())
}

/// Bounded catalog discovery; annotations describe actual profiles and grant no execution authority.
#[pyfunction]
#[pyo3(signature=(category=None,*,include_metadata=false,include_contracts=false,max_output_bytes=None))]
fn operations(
    py: Python<'_>,
    category: Option<&str>,
    include_metadata: bool,
    include_contracts: bool,
    max_output_bytes: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    let limit = discovery_limit(max_output_bytes, "ops.list")?;
    let limit = if include_contracts && max_output_bytes.is_none() {
        catalog::contracts::MAX_DOCUMENT_BYTES
    } else {
        limit
    };
    let writer = if include_contracts {
        catalog::contracts::discovery_document
    } else {
        catalog::discovery_document
    };
    let text = writer(
        catalog::DiscoveryRequest::List { category },
        catalog::DiscoveryFormat::DirectJson {
            metadata: include_metadata,
        },
        limit,
    )
    .map_err(file_error)?;
    Ok(py.import("json")?.call_method1("loads", (text,))?.unbind())
}
/// Describe an exact stable ID with optional profile facts; aliases are not lookup IDs.
#[pyfunction]
#[pyo3(signature=(id,*,include_metadata=false,include_contracts=false,max_output_bytes=None))]
fn describe_operation(
    py: Python<'_>,
    id: &str,
    include_metadata: bool,
    include_contracts: bool,
    max_output_bytes: Option<&Bound<'_, PyAny>>,
) -> PyResult<Py<PyAny>> {
    let limit = discovery_limit(max_output_bytes, "ops.describe")?;
    let limit = if include_contracts && max_output_bytes.is_none() {
        catalog::contracts::MAX_DOCUMENT_BYTES
    } else {
        limit
    };
    let writer = if include_contracts {
        catalog::contracts::discovery_document
    } else {
        catalog::discovery_document
    };
    let text = writer(
        catalog::DiscoveryRequest::Describe { id },
        catalog::DiscoveryFormat::DirectJson {
            metadata: include_metadata,
        },
        limit,
    )
    .map_err(file_error)?;
    Ok(py.import("json")?.call_method1("loads", (text,))?.unbind())
}
fn discovery_limit(value: Option<&Bound<'_, PyAny>>, op: &'static str) -> PyResult<usize> {
    value
        .map(|v| modular::operand(v, op, "max_output_bytes"))
        .transpose()?
        .map(|n| {
            usize::try_from(n).map_err(|_| {
                file_error(
                    cube_core::errors::OperationError::new(
                        cube_core::errors::ErrorCode::InvalidParameter,
                        "discovery limit exceeds platform bounds",
                    )
                    .operation(op)
                    .parameter("max_output_bytes"),
                )
            })
        })
        .transpose()
        .map(|v| v.unwrap_or(catalog::MAX_DISCOVERY_BYTES))
}

/// Encode bytes as padded standard Base32 using uppercase letters.
#[pyfunction]
fn base32_encode(data: &[u8]) -> String {
    encoding::base32_encode(data)
}

/// Decode strict uppercase Base32 with canonical padding. Invalid input raises ValueError.
#[pyfunction]
fn base32_decode<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = encoding::base32_decode(text).map_err(invalid_input)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Encode bytes as Bitcoin Base58, preserving leading zero bytes as 1.
#[pyfunction]
fn base58_encode(data: &[u8]) -> String {
    encoding::base58_encode(data)
}

/// Decode strict Bitcoin Base58 to bytes. Invalid input raises ValueError.
#[pyfunction]
fn base58_decode<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = encoding::base58_decode(text).map_err(invalid_input)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Encode bytes as padded standard Base64.
#[pyfunction]
fn base64_encode(data: &[u8]) -> String {
    encoding::base64_encode(data)
}

/// Decode strict, padded standard Base64. Invalid input raises ValueError.
#[pyfunction]
fn base64_decode<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = encoding::base64_decode(text).map_err(invalid_input)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Encode bytes as lowercase hexadecimal digits.
#[pyfunction]
fn hex_encode(data: &[u8]) -> String {
    encoding::hex_encode(data)
}

/// Decode hexadecimal digits in either case. Invalid input raises ValueError.
#[pyfunction]
fn hex_decode<'py>(py: Python<'py>, text: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = encoding::hex_decode(text).map_err(invalid_input)?;
    Ok(PyBytes::new(py, &bytes))
}

/// Encode text by an ASCII Caesar shift from -2147483648 to 2147483647.
///
/// Shifts are normalized modulo 26; case and non-ASCII characters are preserved
/// without normalization. This is an educational cipher, not secure encryption.
/// Out-of-range integers raise OverflowError; incorrect types raise TypeError.
#[pyfunction]
fn caesar_encode(text: &str, shift: i32) -> String {
    ciphers::caesar_encode(text, shift)
}

/// Decode text with the same signed 32-bit shift used for Caesar encoding.
///
/// Only ASCII letters rotate. All other characters are preserved unchanged.
/// The inverse is safe for every shift, including -2147483648.
/// Out-of-range integers raise OverflowError; incorrect types raise TypeError.
#[pyfunction]
fn caesar_decode(text: &str, shift: i32) -> String {
    ciphers::caesar_decode(text, shift)
}

/// Rotate ASCII letters by 13, preserving all other characters.
#[pyfunction]
fn rot13(text: &str) -> String {
    ciphers::rot13(text)
}

/// Extract scalars using caller-supplied source and comma-separated book coordinates.
#[pyfunction]
#[pyo3(signature=(source,coordinates,*,scheme="word_character",index_base=1))]
fn book_decode(source: &str, coordinates: &str, scheme: &str, index_base: u8) -> PyResult<String> {
    ciphers::book::decode(
        source,
        coordinates,
        ciphers::book::Scheme::parse(scheme).map_err(file_error)?,
        index_base,
    )
    .map_err(file_error)
}

/// Compute CRC-32/ISO-HDLC (IEEE) as eight lowercase hexadecimal digits.
///
/// Accepts arbitrary bytes, preserves leading zeroes, and returns 00000000 for
/// empty input. This is a checksum, not a cryptographic hash.
#[pyfunction]
fn crc32(data: &[u8]) -> String {
    hashing::crc32(data)
}

/// Compute RIPEMD-160 as 40 lowercase hexadecimal digits; input <=16 MiB.
#[pyfunction]
fn sha224(data: &[u8]) -> PyResult<String> {
    hashing::sha224(data).map_err(file_error)
}
#[pyfunction]
fn sha384(data: &[u8]) -> PyResult<String> {
    hashing::sha384(data).map_err(file_error)
}
#[pyfunction]
fn sha512_224(data: &[u8]) -> PyResult<String> {
    hashing::sha512_224(data).map_err(file_error)
}
#[pyfunction]
fn sha512_256(data: &[u8]) -> PyResult<String> {
    hashing::sha512_256(data).map_err(file_error)
}
#[pyfunction]
fn sha3_224(data: &[u8]) -> PyResult<String> {
    hashing::sha3_224(data).map_err(file_error)
}
#[pyfunction]
fn sha3_256(data: &[u8]) -> PyResult<String> {
    hashing::sha3_256(data).map_err(file_error)
}
#[pyfunction]
fn sha3_384(data: &[u8]) -> PyResult<String> {
    hashing::sha3_384(data).map_err(file_error)
}
#[pyfunction]
fn sha3_512(data: &[u8]) -> PyResult<String> {
    hashing::sha3_512(data).map_err(file_error)
}
#[pyfunction]
fn keccak224(data: &[u8]) -> PyResult<String> {
    hashing::keccak224(data).map_err(file_error)
}
#[pyfunction]
fn keccak384(data: &[u8]) -> PyResult<String> {
    hashing::keccak384(data).map_err(file_error)
}
#[pyfunction]
fn keccak512(data: &[u8]) -> PyResult<String> {
    hashing::keccak512(data).map_err(file_error)
}
#[pyfunction]
fn ripemd128(data: &[u8]) -> PyResult<String> {
    hashing::ripemd128(data).map_err(file_error)
}
#[pyfunction]
fn ripemd256(data: &[u8]) -> PyResult<String> {
    hashing::ripemd256(data).map_err(file_error)
}
#[pyfunction]
fn ripemd320(data: &[u8]) -> PyResult<String> {
    hashing::ripemd320(data).map_err(file_error)
}
#[pyfunction]
fn blake2b512(data: &[u8]) -> PyResult<String> {
    hashing::blake2b512(data).map_err(file_error)
}
#[pyfunction]
fn blake2s256(data: &[u8]) -> PyResult<String> {
    hashing::blake2s256(data).map_err(file_error)
}
#[pyfunction]
fn blake3(data: &[u8]) -> PyResult<String> {
    hashing::blake3(data).map_err(file_error)
}
#[pyfunction]
fn md4(data: &[u8]) -> PyResult<String> {
    hashing::md4(data).map_err(file_error)
}
#[pyfunction]
fn whirlpool(data: &[u8]) -> PyResult<String> {
    hashing::whirlpool(data).map_err(file_error)
}
#[pyfunction]
fn crc8_smbus(data: &[u8]) -> PyResult<String> {
    hashing::crc8_smbus(data).map_err(file_error)
}
#[pyfunction]
fn crc16_arc(data: &[u8]) -> PyResult<String> {
    hashing::crc16_arc(data).map_err(file_error)
}
#[pyfunction]
fn crc64_ecma182(data: &[u8]) -> PyResult<String> {
    hashing::crc64_ecma182(data).map_err(file_error)
}
#[pyfunction]
fn adler32(data: &[u8]) -> PyResult<String> {
    hashing::adler32(data).map_err(file_error)
}
#[pyfunction]
fn fletcher16(data: &[u8]) -> PyResult<String> {
    hashing::fletcher16(data).map_err(file_error)
}
#[pyfunction]
fn fletcher32(data: &[u8]) -> PyResult<String> {
    hashing::fletcher32(data).map_err(file_error)
}
#[pyfunction]
fn keccak256(data: &[u8]) -> PyResult<String> {
    hashing::keccak256(data).map_err(file_error)
}
#[pyfunction]
fn ripemd160(data: &[u8]) -> PyResult<String> {
    hashing::ripemd160(data).map_err(file_error)
}

/// Compute SHA-256 as 64 lowercase hexadecimal digits.
#[pyfunction]
fn sha256(data: &[u8]) -> String {
    hashing::sha256(data)
}

/// Exact SHA-512 digest of bytes, 128 lowercase hex digits.
#[pyfunction]
fn sha512(data: &[u8]) -> String {
    hashing::sha512(data)
}
/// Legacy SHA-1; unsuitable for collision-resistant security.
#[pyfunction]
fn sha1(data: &[u8]) -> String {
    hashing::sha1(data)
}
/// Legacy MD5; unsuitable for collision-resistant security.
#[pyfunction]
fn md5(data: &[u8]) -> String {
    hashing::md5(data)
}
/// CRC-32/ISCSI (CRC32C), eight hex digits; not cryptographic.
#[pyfunction]
fn crc32c(data: &[u8]) -> String {
    hashing::crc32c(data)
}
/// CRC-16/IBM-3740, four hex digits; not cryptographic.
#[pyfunction]
fn crc16_ibm3740(data: &[u8]) -> String {
    hashing::crc16_ibm3740(data)
}

/// XOR bytes with a repeating key. An empty key raises ValueError.
#[pyfunction]
fn xor<'py>(py: Python<'py>, data: &[u8], key: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = binary::xor(data, key).map_err(invalid_input)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    pipeline::register(module)?;
    investigation::register(module)?;
    recipe::register(module)?;
    audio::register(module)?;
    video::register(module)?;
    web::register(module)?;
    binaryops::register(module)?;
    byte_text::register(module)?;
    representation::register(module)?;
    kdf::register(module)?;
    combinatorics::register(module)?;
    multiset::register(module)?;
    sequence::register(module)?;
    text_profiles::register(module)?;
    numeric_analysis::register(module)?;
    formal::register(module)?;
    binary_formats::register(module)?;
    bounded_formats::register(module)?;
    lexical::register(module)?;
    probability::register(module)?;
    boolean::register(module)?;
    graph::register(module)?;
    esolang::register(module)?;
    textops::register(module)?;
    composition::register(module)?;
    structured_composition::register(module)?;
    unicode::register(module)?;
    values::register(module)?;
    word::register(module)?;
    traversal::register(module)?;
    puzzles::register(module)?;
    mono::register(module)?;
    historical::register(module)?;
    headlines::register(module)?;
    numbered_key::register(module)?;
    numeric_puzzles::register(module)?;
    word_codes::register(module)?;
    symbolic_alphabet::register(module)?;
    solresol::register(module)?;
    poly::register(module)?;
    vigenere_keys::register(module)?;
    cryptanalysis::register(module)?;
    enigma::register(module)?;
    mechanical::register(module)?;
    aes_blocks::register(module)?;
    key_wrap::register(module)?;
    openssl::register(module)?;
    age::register(module)?;
    dh::register(module)?;
    ecdh::register(module)?;
    rsa::register(module)?;
    sm2::register(module)?;
    ies::register(module)?;
    group_encryption::register(module)?;
    historical_public_key::register(module)?;
    ml_kem::register(module)?;
    homomorphic::register(module)?;
    lattice_reference::register(module)?;
    fpe::register(module)?;
    modern_aead::register(module)?;
    block_profiles::register(module)?;
    xxtea::register(module)?;
    stream::register(module)?;
    fraction::register(module)?;
    puzzlecodes::register(module)?;
    combinations::register(module)?;
    constants::register(module)?;
    alphabet::register(module)?;
    modular::register(module)?;
    digital::register(module)?;
    base58check::register(module)?;
    blockchain::register(module)?;
    candidates::register(module)?;
    module.add_class::<image::PyImage>()?;
    module.add_function(wrap_pyfunction!(image::image_pairs, module)?)?;
    module.add_function(wrap_pyfunction!(
        image_profiles::execute_image_profile,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(
        signal_profiles::execute_signal_profile,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(
        signal_profiles::execute_legacy_profile,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(
        signal_profiles::execute_protocol_profile,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(
        signal_profiles::execute_game_profile,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(
        signal_profiles::execute_conversion,
        module
    )?)?;
    module.add_function(wrap_pyfunction!(image::png_chunks, module)?)?;
    module.add_function(wrap_pyfunction!(inspect_exif, module)?)?;
    module.add_function(wrap_pyfunction!(file_exif, module)?)?;
    module.add_function(wrap_pyfunction!(appended_data, module)?)?;
    module.add_function(wrap_pyfunction!(file_hex, module)?)?;
    module.add_function(wrap_pyfunction!(file_strings, module)?)?;
    module.add_function(wrap_pyfunction!(compare_files, module)?)?;
    module.add_function(wrap_pyfunction!(file_signatures, module)?)?;
    module.add_function(wrap_pyfunction!(inspect_file, module)?)?;
    module.add_function(wrap_pyfunction!(scan_file, module)?)?;
    module.add_function(wrap_pyfunction!(extract_bytes, module)?)?;
    module.add_function(wrap_pyfunction!(extract_file_range, module)?)?;
    module.add_function(wrap_pyfunction!(copy_file_range, module)?)?;
    module.add_function(wrap_pyfunction!(operations, module)?)?;
    module.add_function(wrap_pyfunction!(describe_operation, module)?)?;
    module.add_function(wrap_pyfunction!(validate_zip, module)?)?;
    module.add_function(wrap_pyfunction!(validate_zip_file, module)?)?;
    module.add_function(wrap_pyfunction!(carve_file, module)?)?;
    module.add_function(wrap_pyfunction!(base32_encode, module)?)?;
    module.add_function(wrap_pyfunction!(base32_decode, module)?)?;
    module.add_function(wrap_pyfunction!(base58_encode, module)?)?;
    module.add_function(wrap_pyfunction!(base58_decode, module)?)?;
    module.add_function(wrap_pyfunction!(base64_encode, module)?)?;
    module.add_function(wrap_pyfunction!(base64_decode, module)?)?;
    module.add_function(wrap_pyfunction!(hex_encode, module)?)?;
    module.add_function(wrap_pyfunction!(hex_decode, module)?)?;
    module.add_function(wrap_pyfunction!(caesar_encode, module)?)?;
    module.add_function(wrap_pyfunction!(caesar_decode, module)?)?;
    module.add_function(wrap_pyfunction!(rot13, module)?)?;
    module.add_function(wrap_pyfunction!(book_decode, module)?)?;
    module.add_function(wrap_pyfunction!(crc32, module)?)?;
    module.add_function(wrap_pyfunction!(sha256, module)?)?;
    module.add_function(wrap_pyfunction!(ripemd160, module)?)?;
    module.add_function(wrap_pyfunction!(keccak256, module)?)?;
    module.add_function(wrap_pyfunction!(sha224, module)?)?;
    module.add_function(wrap_pyfunction!(sha384, module)?)?;
    module.add_function(wrap_pyfunction!(sha512_224, module)?)?;
    module.add_function(wrap_pyfunction!(sha512_256, module)?)?;
    module.add_function(wrap_pyfunction!(sha3_224, module)?)?;
    module.add_function(wrap_pyfunction!(sha3_256, module)?)?;
    module.add_function(wrap_pyfunction!(sha3_384, module)?)?;
    module.add_function(wrap_pyfunction!(sha3_512, module)?)?;
    module.add_function(wrap_pyfunction!(keccak224, module)?)?;
    module.add_function(wrap_pyfunction!(keccak384, module)?)?;
    module.add_function(wrap_pyfunction!(keccak512, module)?)?;
    module.add_function(wrap_pyfunction!(ripemd128, module)?)?;
    module.add_function(wrap_pyfunction!(ripemd256, module)?)?;
    module.add_function(wrap_pyfunction!(ripemd320, module)?)?;
    module.add_function(wrap_pyfunction!(blake2b512, module)?)?;
    module.add_function(wrap_pyfunction!(blake2s256, module)?)?;
    module.add_function(wrap_pyfunction!(blake3, module)?)?;
    module.add_function(wrap_pyfunction!(md4, module)?)?;
    module.add_function(wrap_pyfunction!(whirlpool, module)?)?;
    module.add_function(wrap_pyfunction!(crc8_smbus, module)?)?;
    module.add_function(wrap_pyfunction!(crc16_arc, module)?)?;
    module.add_function(wrap_pyfunction!(crc64_ecma182, module)?)?;
    module.add_function(wrap_pyfunction!(adler32, module)?)?;
    module.add_function(wrap_pyfunction!(fletcher16, module)?)?;
    module.add_function(wrap_pyfunction!(fletcher32, module)?)?;
    module.add_function(wrap_pyfunction!(sha512, module)?)?;
    module.add_function(wrap_pyfunction!(sha1, module)?)?;
    module.add_function(wrap_pyfunction!(md5, module)?)?;
    module.add_function(wrap_pyfunction!(crc32c, module)?)?;
    module.add_function(wrap_pyfunction!(crc16_ibm3740, module)?)?;
    module.add_function(wrap_pyfunction!(xor, module)?)?;
    Ok(())
}
