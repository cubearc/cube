use cube_core::{
    encoding::conversion::{
        self, Format, Input, InputPadding, Options, Payload, Preset, Separator, Whitespace,
    },
    errors::ErrorCode,
    operations::execution::{self, Budget},
    text::transcode::{self, Charset, LossPolicy, SourceBom, TargetBom},
};
use serde_json::{Value, json};

fn convert_text(source: &str, from: Format, to: Format) -> Payload {
    conversion::convert(Input::Text(source), Options::new(from, to))
        .unwrap()
        .output
}

fn render(input: &[u8], to: Format) -> Payload {
    conversion::convert(Input::Bytes(input), Options::new(Format::Raw, to))
        .unwrap()
        .output
}

#[test]
fn reviewed_cases_match_live_named_ports() {
    let fixtures: Value =
        serde_json::from_str(include_str!("../src/encoding/conversion/fixtures.json")).unwrap();
    for (id, row) in fixtures.as_object().unwrap() {
        let budget = Budget {
            input_bytes: conversion::MAX_BYTES + 4096,
            output_bytes: conversion::MAX_OUTPUT + 65536,
            ..Budget::default()
        };
        let actual = execution::invoke(id, 1, &row["inputs"], &row["parameters"], budget).unwrap();
        assert_eq!(actual, row["outputs"], "{id}");
    }
}

#[test]
fn complete_named_matrix_preserves_leading_nul_and_ascii() {
    use Format::*;
    let raw = b"\0Ab\n";
    let formats = [
        Raw,
        Ascii,
        Utf8,
        Hex,
        Binary,
        Octal,
        Decimal,
        DecimalFixed,
        Base32,
        Base32hex,
        Base64,
        Base64url,
        Base58,
        Ascii85,
        Ascii85Bare,
        Z85,
        Base85Rfc1924Blocks,
        CrockfordBase32Bytes,
    ];
    for source in formats {
        let encoded = render(raw, source);
        let input = match &encoded {
            Payload::Bytes(b) => Input::Bytes(b),
            Payload::Text(s) => Input::Text(s),
        };
        for target in formats {
            let result = conversion::convert(input, Options::new(source, target)).unwrap();
            assert_eq!(
                result.output,
                render(raw, target),
                "{source:?} -> {target:?}"
            );
            assert_eq!(result.report.decoded_bytes, raw.len());
        }
    }
    assert_eq!(convert_text("41", Ascii, Hex).as_bytes(), b"3431");
    assert_eq!(convert_text("41", Hex, Ascii).as_bytes(), b"A");
    assert_eq!(convert_text("é", Utf8, Hex).as_bytes(), b"c3a9");
    assert_eq!(convert_text("AP8=", Base64, Hex).as_bytes(), b"00ff");
    assert_eq!(convert_text("666f6f", Hex, Base32).as_bytes(), b"MZXW6===");
    assert_eq!(
        convert_text("666f6f", Hex, Base32hex).as_bytes(),
        b"CPNMU==="
    );
    assert!(conversion::convert(Input::Text("ff"), Options::new(Hex, Ascii)).is_err());
    assert!(conversion::convert(Input::Text("A"), Options::new(Raw, Ascii)).is_err());
    let printable = "864fd26fb559f75b";
    assert_eq!(convert_text(printable, Hex, Z85).as_bytes(), b"HelloWorld");
    assert_eq!(
        convert_text("HelloWorld", Z85, Hex).as_bytes(),
        printable.as_bytes()
    );
    assert_eq!(render(b"hello", Base85Rfc1924Blocks).as_bytes(), b"Xk~0{Zv");
}

#[test]
fn strict_and_relaxed_are_independent_and_offsets_survive_cleaning() {
    use Format::*;
    let mut opts = Options::new(Base64, Hex);
    assert_eq!(
        conversion::convert(Input::Text("Zm8"), opts)
            .unwrap_err()
            .offset,
        Some(3)
    );
    opts.preset = Preset::Relaxed;
    let result = conversion::convert(Input::Text(" \t\n\x0b\x0c\rZm8"), opts).unwrap();
    assert_eq!(result.output.as_bytes(), b"666f");
    assert_eq!(result.report.normalization.total, 7);
    assert_eq!(
        conversion::convert(Input::Text("  Z\tm*8"), opts)
            .unwrap_err()
            .offset,
        Some(5)
    );
    for source in [
        "A",
        "A===",
        "AP9=",
        "A=AA",
        "AA==AA==",
        "AA=",
        "AA_+",
        "éAA=",
        "AA\u{a0}==",
    ] {
        assert!(
            conversion::convert(Input::Text(source), opts).is_err(),
            "{source}"
        );
    }
    opts.source.whitespace = Some(Whitespace::Reject);
    assert!(conversion::convert(Input::Text(" Zm8"), opts).is_err());
    opts.source.padding = Some(InputPadding::Forbid);
    assert!(conversion::convert(Input::Text("Zm8="), opts).is_err());
    assert_eq!(
        conversion::convert(Input::Text("Zm8"), opts)
            .unwrap()
            .report
            .normalization
            .total,
        0
    );

    let mut opts = Options::new(Hex, Hex);
    opts.preset = Preset::Relaxed;
    opts.source.allow_hex_prefix = Some(true);
    assert_eq!(
        conversion::convert(Input::Text(" \t0xA\t?"), opts)
            .unwrap_err()
            .offset,
        Some(6)
    );
    assert_eq!(
        conversion::convert(Input::Text("0X00FF"), opts)
            .unwrap()
            .output
            .as_bytes(),
        b"00ff"
    );
    let mut to_ascii = opts;
    to_ascii.to = Ascii;
    assert_eq!(
        conversion::convert(Input::Text(" \t0x41FF"), to_ascii)
            .unwrap_err()
            .offset,
        Some(6)
    );
    opts.source.allow_hex_prefix = Some(false);
    assert!(conversion::convert(Input::Text("0X00FF"), opts).is_err());

    let mut opts = Options::new(Base32, Hex);
    opts.preset = Preset::Relaxed;
    for raw in [b"f".as_slice(), b"fo", b"foo", b"foob", b"fooba", b"foobar"] {
        let encoded = cube_core::encoding::base32_encode(raw).to_lowercase();
        let source = encoded.trim_end_matches('=');
        assert_eq!(
            conversion::convert(Input::Text(source), opts)
                .unwrap()
                .output
                .as_bytes(),
            cube_core::encoding::hex_encode(raw).as_bytes()
        );
    }
    opts.source.lowercase_base32 = Some(false);
    assert!(conversion::convert(Input::Text("mzxw6==="), opts).is_err());
    assert!(cube_core::encoding::base32_decode("mzxw6===").is_err());
    assert!(cube_core::encoding::base64_decode("Zm8").is_err());
    let input = format!("{}Zm8", " ".repeat(400));
    let mut opts = Options::new(Base64, Raw);
    opts.preset = Preset::Relaxed;
    let result = conversion::convert(Input::Text(&input), opts).unwrap();
    assert_eq!(result.report.normalization.total, 401);
    assert!(result.report.normalization.truncated);
}

#[test]
fn byte_tokens_enforce_widths_separators_values_and_offsets() {
    use Format::*;
    let raw: Vec<u8> = (0..=255).collect();
    for format in [Binary, Octal, Decimal, DecimalFixed] {
        for sep in [
            Separator::Space,
            Separator::Comma,
            Separator::Colon,
            Separator::Compact,
        ] {
            let mut write = Options::new(Raw, format);
            write.target.separator = Some(sep);
            let result = conversion::convert(Input::Bytes(&raw), write);
            if format == Decimal && sep == Separator::Compact {
                assert_eq!(result.unwrap_err().code, ErrorCode::InvalidParameter);
                continue;
            }
            let Payload::Text(value) = result.unwrap().output else {
                panic!("text result")
            };
            let mut decode = Options::new(format, Raw);
            decode.source.separator = Some(sep);
            assert_eq!(
                conversion::convert(Input::Text(&value), decode)
                    .unwrap()
                    .output
                    .as_bytes(),
                raw
            );
        }
        assert_eq!(convert_text("", format, Raw).as_bytes(), b"");
    }
    assert_eq!(render(b"ABC", Decimal).as_bytes(), b"65 66 67");
    for invalid in [
        "256", "+1", "-1", "1.0", "١", " 1", "1  2", "1 ", "01", "01,02", "0x10",
    ] {
        assert!(
            conversion::convert(Input::Text(invalid), Options::new(Decimal, Raw)).is_err(),
            "{invalid}"
        );
    }
    let mut opts = Options::new(Decimal, Raw);
    opts.source.separator = Some(Separator::Comma);
    opts.source.allow_decimal_leading_zeros = Some(true);
    assert_eq!(
        conversion::convert(Input::Text("001,000,255"), opts)
            .unwrap()
            .output
            .as_bytes(),
        [1, 0, 255]
    );
    assert_eq!(
        conversion::convert(Input::Text("001,256"), opts)
            .unwrap_err()
            .offset,
        Some(4)
    );
    for (source, format) in [
        ("256", DecimalFixed),
        ("00", DecimalFixed),
        ("400", Octal),
        ("00000002", Binary),
        ("AA", Z85),
        ("#####", Z85),
        ("~~~~~", Base85Rfc1924Blocks),
    ] {
        assert!(conversion::convert(Input::Text(source), Options::new(format, Raw)).is_err());
    }
}

#[test]
fn crockford_keeps_octet_length_and_rejects_unqualified_spellings() {
    use Format::*;
    let samples: &[(&[u8], &str)] = &[
        (b"", ""),
        (b"\0", "00"),
        (b"\0\0", "0000"),
        (b"\0\xff", "03ZG"),
        (b"foo", "CSQPY"),
    ];
    for (raw, encoded) in samples {
        assert_eq!(
            render(raw, CrockfordBase32Bytes).as_bytes(),
            encoded.as_bytes()
        );
        assert_eq!(
            convert_text(encoded, CrockfordBase32Bytes, Raw).as_bytes(),
            *raw
        );
    }
    let mut relaxed = Options::new(CrockfordBase32Bytes, Raw);
    relaxed.preset = Preset::Relaxed;
    let result = conversion::convert(Input::Text("o3-zg"), relaxed).unwrap();
    assert_eq!(result.output.as_bytes(), b"\0\xff");
    assert_eq!(result.report.normalization.total, 4);
    for invalid in ["A", "01", "03ZH", "00=", "00*", "00U", "00~", "00-", "o0"] {
        assert!(
            conversion::convert(
                Input::Text(invalid),
                Options::new(CrockfordBase32Bytes, Raw)
            )
            .is_err(),
            "{invalid}"
        );
    }
    relaxed.source.crockford_aliases = Some(false);
    assert!(conversion::convert(Input::Text("o3-zg"), relaxed).is_err());
}

#[test]
fn preflight_applies_transport_and_nonlinear_bounds() {
    use Format::*;
    let maximum = vec![0u8; conversion::MAX_BYTES];
    assert_eq!(
        render(&maximum, Binary).as_bytes().len(),
        conversion::MAX_BYTES * 9 - 1
    );
    let over = vec![0u8; conversion::MAX_BYTES + 1];
    assert_eq!(
        conversion::convert(Input::Bytes(&over), Options::new(Raw, Decimal))
            .unwrap_err()
            .code,
        ErrorCode::ResourceLimit
    );
    let over = "0".repeat(conversion::MAX_BYTES + 1);
    assert_eq!(
        conversion::convert(Input::Text(&over), Options::new(Decimal, Raw))
            .unwrap_err()
            .code,
        ErrorCode::ResourceLimit
    );
    assert_eq!(render(&[0u8; 4096], Base58).as_bytes(), b"1".repeat(4096));
    assert_eq!(
        conversion::convert(Input::Bytes(&[0u8; 4097]), Options::new(Raw, Base58))
            .unwrap_err()
            .code,
        ErrorCode::ResourceLimit
    );
    let mut options = Options::new(Raw, Base58);
    options.max_work = Some(100);
    assert_eq!(
        conversion::convert(Input::Bytes(&[0u8; 10]), options)
            .unwrap_err()
            .code,
        ErrorCode::ResourceLimit
    );
}

#[test]
fn explicit_charsets_preserve_scalars_endian_and_boms() {
    use Charset::*;
    let utf8 = "A\0é€😀\u{10ffff}".as_bytes();
    let pairs = [
        (
            Utf16Le,
            vec![
                0x41, 0, 0, 0, 0xe9, 0, 0xac, 0x20, 0x3d, 0xd8, 0, 0xde, 0xff, 0xdb, 0xff, 0xdf,
            ],
        ),
        (
            Utf16Be,
            vec![
                0, 0x41, 0, 0, 0, 0xe9, 0x20, 0xac, 0xd8, 0x3d, 0xde, 0, 0xdb, 0xff, 0xdf, 0xff,
            ],
        ),
        (
            Utf32Le,
            vec![
                0x41, 0, 0, 0, 0, 0, 0, 0, 0xe9, 0, 0, 0, 0xac, 0x20, 0, 0, 0, 0xf6, 1, 0, 0xff,
                0xff, 0x10, 0,
            ],
        ),
        (
            Utf32Be,
            vec![
                0, 0, 0, 0x41, 0, 0, 0, 0, 0, 0, 0, 0xe9, 0, 0, 0x20, 0xac, 0, 1, 0xf6, 0, 0, 0x10,
                0xff, 0xff,
            ],
        ),
    ];
    for (charset, bytes) in pairs {
        assert_eq!(
            transcode::transcode(utf8, transcode::Options::new(Utf8, charset))
                .unwrap()
                .output,
            bytes
        );
        assert_eq!(
            transcode::transcode(&bytes, transcode::Options::new(charset, Utf8))
                .unwrap()
                .output,
            utf8
        );
        let mut from = transcode::Options::new(Utf8, charset);
        from.target_bom = Some(TargetBom::Emit);
        let with_bom = transcode::transcode(utf8, from).unwrap();
        assert!(with_bom.report.emitted_bom);
        let mut to = transcode::Options::new(charset, Utf8);
        to.source_bom = Some(SourceBom::Require);
        let restored = transcode::transcode(&with_bom.output, to).unwrap();
        assert!(restored.report.consumed_bom);
        assert_eq!(restored.output, utf8);
        assert!(transcode::transcode(&bytes, to).is_err());
        to.source_bom = Some(SourceBom::Forbid);
        assert!(transcode::transcode(&with_bom.output, to).is_err());
        to.source_bom = Some(SourceBom::Preserve);
        assert!(
            transcode::transcode(&with_bom.output, to)
                .unwrap()
                .output
                .starts_with(b"\xef\xbb\xbf")
        );
        to.source_bom = Some(SourceBom::Strip);
        assert_eq!(transcode::transcode(&bytes, to).unwrap().output, utf8);
    }
    let same = transcode::transcode(
        b"\xef\xbb\xbf\xef\xbb\xbf",
        transcode::Options::new(Utf8, Utf8),
    )
    .unwrap();
    assert_eq!(same.output, b"\xef\xbb\xbf\xef\xbb\xbf");
    let mut opts = transcode::Options::new(Utf16Le, Utf8);
    opts.source_bom = Some(SourceBom::Strip);
    assert_eq!(
        transcode::transcode(b"\xfe\xff", opts).unwrap_err().offset,
        Some(0)
    );
}

#[test]
fn loss_policies_preserve_original_byte_offsets_and_counts() {
    use Charset::*;
    let run =
        |bytes: &[u8], from, to| transcode::transcode(bytes, transcode::Options::new(from, to));
    assert_eq!(run("é".as_bytes(), Utf8, Iso8859_1).unwrap().output, [0xe9]);
    assert_eq!(
        run(&[0xe9], Iso8859_1, Utf8).unwrap().output,
        "é".as_bytes()
    );
    assert_eq!(
        run(&[0x80], Windows1252, Utf8).unwrap().output,
        "€".as_bytes()
    );
    assert_eq!(
        run(&[0x80], Iso8859_1, Utf8).unwrap().output,
        "\u{80}".as_bytes()
    );
    assert_eq!(
        run("Aé".as_bytes(), Utf8, Ascii).unwrap_err().offset,
        Some(1)
    );
    for code in [0x81, 0x8d, 0x8f, 0x90, 0x9d] {
        assert_eq!(
            run(&[0, code], Windows1252, Utf8).unwrap_err().offset,
            Some(1)
        );
    }
    for (bytes, cs, offset) in [
        (&[0x41, 0xed, 0xa0, 0x80][..], Utf8, 1),
        (&[0xc0, 0x80][..], Utf8, 0),
        (&[0x41, 0, 0xff, 0xdb, 0x61, 0][..], Utf16Le, 2),
        (&[0, 0xd8, 0, 0][..], Utf32Le, 0),
        (&[0, 0x11, 0, 0][..], Utf32Be, 0),
        (&[0, 0, 0][..], Utf32Le, 0),
    ] {
        assert_eq!(run(bytes, cs, Utf8).unwrap_err().offset, Some(offset));
    }
    let mut options = transcode::Options::new(Utf8, Ascii);
    options.decode_errors = LossPolicy::Replace;
    options.encode_errors = LossPolicy::Replace;
    let replaced = transcode::transcode(b"A\xe1\x80Z\xf0\x9f", options).unwrap();
    assert_eq!(replaced.output, b"A?Z?");
    assert_eq!(
        (replaced.report.decode_losses, replaced.report.encode_losses),
        (2, 2)
    );
    let report = serde_json::to_value(replaced.report).unwrap();
    assert_eq!(
        report["diagnostics"][0],
        json!({"stage":"decode","byte_offset":1,"scalar_offset":1,"source_length":2,"policy":"replace"})
    );
    assert_eq!(report["diagnostics"][2]["byte_offset"], 4);
    options.decode_errors = LossPolicy::Ignore;
    options.encode_errors = LossPolicy::Ignore;
    let ignored = transcode::transcode(&[0xff; 270], options).unwrap();
    assert!(ignored.output.is_empty());
    assert_eq!(ignored.report.decode_losses, 270);
    assert!(ignored.report.truncated);
    let max = vec![b'A'; transcode::MAX_INPUT];
    let mut options = transcode::Options::new(Ascii, Utf32Le);
    assert_eq!(
        transcode::transcode(&max, options).unwrap().output.len(),
        transcode::MAX_OUTPUT
    );
    options.target_bom = Some(TargetBom::Emit);
    assert_eq!(
        transcode::transcode(&max, options).unwrap_err().code,
        ErrorCode::ResourceLimit
    );
    assert_eq!(
        transcode::transcode(&[0; transcode::MAX_INPUT + 1], options)
            .unwrap_err()
            .code,
        ErrorCode::ResourceLimit
    );
}
