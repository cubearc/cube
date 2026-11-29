use cube_core::protocol::{fields, framing, gsm, identifier, mime, time};

#[test]
fn mime_encodes_crlf_and_binary_trailing_whitespace() {
    assert_eq!(mime::base64_encode(b"Man").unwrap(), b"TWFu");
    assert_eq!(mime::base64_decode(b"T W\r\nF\tu").unwrap(), b"Man");
    assert!(mime::base64_decode(b"TWFu!").is_err());
    assert_eq!(
        mime::quoted_encode(b"a \r\nb\t", mime::Mode::Text).unwrap(),
        b"a=20\r\nb=09"
    );
    assert_eq!(
        mime::quoted_encode(b"\r\n\0", mime::Mode::Binary).unwrap(),
        b"=0D=0A=00"
    );
    assert_eq!(
        mime::quoted_decode(b"a=20=\r\n=09", mime::Mode::Text).unwrap(),
        b"a \t"
    );
    assert_eq!(
        mime::quoted_encode(b"a \t\r\nb  ", mime::Mode::Text).unwrap(),
        b"a=20=09\r\nb=20=20"
    );
    assert_eq!(
        mime::quoted_decode(b"a=20 \t\r\nb  ", mime::Mode::Text).unwrap(),
        b"a \r\nb"
    );
    assert!(mime::quoted_decode(b"=0", mime::Mode::Text).is_err());
    let all = (0..=255).collect::<Vec<_>>();
    for mode in [mime::Mode::Text, mime::Mode::Binary] {
        let encoded = mime::quoted_encode(&all, mode).unwrap();
        assert!(encoded.split(|b| *b == b'\n').all(|line| line.len() <= 77));
        assert_eq!(mime::quoted_decode(&encoded, mode).unwrap(), all);
    }
}

#[test]
fn serial_transports_preserve_the_first_empty_frame_and_exact_extents() {
    let frame = framing::slip_encode(&[0xc0, 0xdb], false, true).unwrap();
    assert_eq!(frame, &[0xdb, 0xdc, 0xdb, 0xdd, 0xc0]);
    let (decoded, used) = framing::slip_decode(b"\xc0rest", false, true).unwrap();
    assert!(decoded.is_empty());
    assert_eq!(used, 1);
    assert!(framing::slip_decode(b"\xdb\xc0", false, true).is_err());
    assert_eq!(
        framing::cobs_encode(&[0x11, 0, 0x22], true).unwrap(),
        &[2, 0x11, 2, 0x22, 0]
    );
    assert_eq!(framing::cobs_encode(&[1; 254], false).unwrap().len(), 255);
    for count in [0, 1, 253, 254, 255, 508] {
        for last in [false, true] {
            let mut payload = vec![1; count];
            if last {
                payload.push(0);
            }
            assert_eq!(
                framing::cobs_decode(&framing::cobs_encode(&payload, false).unwrap(), false)
                    .unwrap(),
                payload
            );
        }
    }
    assert!(framing::cobs_decode(&[3, 1], false).is_err());
}

#[test]
fn fields_preserve_order_offsets_and_raw_octets() {
    let report = fields::parse(b"X: \t\xff \r\nx:two\r\n\r\n", false).unwrap();
    assert_eq!(report.fields[0].name, "X");
    assert_eq!(report.fields[0].raw, b" \t\xff ");
    assert_eq!(report.fields[0].value, b"\xff");
    assert_eq!(report.fields[1].start, 8);
    assert_eq!(report.fields[1].name, "x");
    assert!(fields::parse(b"X: a\n\n", false).is_err());
    assert!(fields::parse(b"X: a\r\n b\r\n\r\n", false).is_err());
    assert!(fields::parse(b"X : a\r\n\r\n", false).is_err());
    let folded = fields::parse(b"X: one\r\n\ttwo\r\n\r\n", true).unwrap();
    assert_eq!(folded.fields[0].raw, b" one\r\n\ttwo");
    assert_eq!(folded.fields[0].value, b"one two");
    let section = [b"X: a\r\n".repeat(1000), b"\r\n".to_vec()].concat();
    assert_eq!(fields::parse(&section, false).unwrap().fields.len(), 1000);
    let excess = [b"X: a\r\n".to_vec(), section].concat();
    assert!(fields::parse(&excess, false).is_err());
}

#[test]
fn timestamps_keep_unknown_offsets_and_negative_subseconds() {
    let t = time::parse_rfc3339("1969-12-31T23:59:59.999999999Z").unwrap();
    assert_eq!(t.unix_seconds, Some(-1));
    assert_eq!(t.nanoseconds, 999_999_999);
    let n = time::from_unix(-1, time::Unit::Milliseconds).unwrap();
    assert_eq!(n.canonical.as_deref(), Some("1969-12-31T23:59:59.999Z"));
    assert_eq!(time::to_unix(&t, time::Unit::Nanoseconds).unwrap(), -1);
    let unknown = time::parse_rfc3339("2024-02-29T12:03:04-00:00").unwrap();
    assert_eq!(unknown.unix_seconds, None);
    assert!(time::to_unix(&unknown, time::Unit::Seconds).is_err());
    assert!(time::parse_rfc3339("2023-02-29T00:00:00Z").is_err());
    assert!(time::parse_rfc3339("2016-12-31T23:59:60Z").is_err());
}

#[test]
fn identifiers_keep_network_byte_order_and_explicit_kinds() {
    let uuid = identifier::parse_uuid("F81D4FAE-7DEC-11D0-A765-00A0C91E6BF6").unwrap();
    assert_eq!(uuid.text, "f81d4fae-7dec-11d0-a765-00a0c91e6bf6");
    assert_eq!(uuid.bytes[0], 0xf8);
    assert_eq!(uuid.version, 1);
    let ulid = identifier::parse_ulid("01ARZ3NDEKTSV4RRFFQ69G5FAV").unwrap();
    assert_eq!(ulid.timestamp_ms, 1_469_922_850_259);
    assert_eq!(identifier::format_ulid(ulid.bytes).text, ulid.text);
    assert!(identifier::parse_ulid("80000000000000000000000000").is_err());
    assert!(identifier::parse_ulid("01ARZ3NDEKTSV4RRFFQ69G5FAI").is_err());
}

#[test]
fn gsm_septets_are_independent_of_alphabet_packing() {
    let septets = gsm::encode("hellohello").unwrap();
    assert_eq!(
        &gsm::pack(&septets, septets.len(), 0).unwrap(),
        &[0xe8, 0x32, 0x9b, 0xfd, 0x46, 0x97, 0xd9, 0xec, 0x37]
    );
    assert_eq!(gsm::encode("^€").unwrap(), [27, 20, 27, 101]);
    assert_eq!(gsm::decode(&[27, 20, 27, 101]).unwrap(), "^€");
    assert!(gsm::decode(&[27]).is_err());
    let basic = (0..128).filter(|&code| code != 27).collect::<Vec<_>>();
    assert_eq!(gsm::encode(&gsm::decode(&basic).unwrap()).unwrap(), basic);
    let extended = [12, 94, 123, 125, 92, 91, 126, 93, 124, 8364]
        .map(|code| char::from_u32(code).unwrap())
        .iter()
        .collect::<String>();
    assert_eq!(
        gsm::encode(&extended).unwrap(),
        [
            27, 10, 27, 20, 27, 40, 27, 41, 27, 47, 27, 60, 27, 61, 27, 62, 27, 64, 27, 101
        ]
    );
    for count in 0..16 {
        for fill in 0..7 {
            let septets = vec![0x7f; count];
            let packed = gsm::pack(&septets, count, fill).unwrap();
            assert_eq!(gsm::unpack(&packed, count, fill).unwrap(), septets);
        }
    }
    assert!(gsm::unpack(&[0x80], 1, 0).is_err());
}

#[test]
fn uri_grammars_keep_separate_percent_and_port_policies() {
    use cube_core::protocol::address::{self, Grammar};
    assert_eq!(
        address::punycode_encode("bücher", true).unwrap(),
        "xn--bcher-kva"
    );
    assert_eq!(
        address::punycode_decode("Bcher-kva", false).unwrap(),
        "Bücher"
    );
    assert_eq!(address::punycode_encode("AbC", false).unwrap(), "AbC-");
    assert!(address::punycode_decode("abc!", false).is_err());
    let rfc = address::parse(
        "HTTP://user@[::1]:99999/a/./b/%7e?q#x",
        None,
        Grammar::Rfc3986,
    )
    .unwrap();
    assert_eq!(rfc.path, "/a/./b/%7e");
    assert_eq!(rfc.port.as_deref(), Some("99999"));
    assert_eq!(rfc.canonical, "http://user@[::1]:99999/a/b/~?q#x");
    assert!(address::parse("https://example.com/bad%zz", None, Grammar::Rfc3986).is_err());
    let url = address::parse(
        "../bad%zz",
        Some("https://bücher.example/sub/"),
        Grammar::Whatwg,
    )
    .unwrap();
    assert_eq!(url.canonical, "https://xn--bcher-kva.example/bad%zz");
    assert!(!url.validation_warnings.is_empty());
    assert!(address::parse("https://example.com:99999", None, Grammar::Whatwg).is_err());
    assert!(address::parse("../a", None, Grammar::Whatwg).is_err());
    // Web Platform Tests, url/resources/urltestdata.json.
    let file = address::parse(
        r"/C|\foo\bar",
        Some("file:///tmp/mock/path"),
        Grammar::Whatwg,
    )
    .unwrap();
    assert_eq!(file.canonical, "file:///C:/foo/bar");
    assert_eq!(file.path, "/C:/foo/bar");
    let data = address::parse("data:text/plain,test#<foo> <bar>", None, Grammar::Whatwg).unwrap();
    assert_eq!(data.canonical, "data:text/plain,test#%3Cfoo%3E%20%3Cbar%3E");
    assert_eq!(data.path, "text/plain,test");
    assert!(data.authority.is_none());
    assert!(address::parse("file://%43%7C", None, Grammar::Whatwg).is_err());
}

#[test]
fn ppp_validates_fcs_compression_and_abort() {
    use cube_core::protocol::ppp::{self, BitOrder, Options, Transport};
    let settings = |transport| Options {
        transport,
        address_control_compression: false,
        protocol_compression: false,
    };
    let octets = settings(Transport::Octets { accm: u32::MAX });
    let (data, count) = ppp::encode(b"\x7e\x7d\xff", 0x0021, octets).unwrap();
    assert_eq!(count, data.len() * 8);
    assert_eq!(&data[..7], &[0x7e, 0xff, 0x7d, 0x23, 0x7d, 0x20, 0x21]);
    let decoded = ppp::decode(&data, None, octets).unwrap();
    assert_eq!(decoded[0].payload, b"\x7e\x7d\xff");
    assert_eq!(decoded[0].fcs16, 0x4247);
    assert!(
        ppp::decode(b"\x7e\x7d\x7e", None, octets)
            .unwrap_err()
            .message
            .contains("abort")
    );
    let compressed = Options {
        address_control_compression: true,
        protocol_compression: true,
        ..octets
    };
    let (compressed_wire, _) = ppp::encode(b"payload", 0x0021, compressed).unwrap();
    assert!(ppp::decode(&compressed_wire, None, octets).is_err());
    let result = ppp::decode(&compressed_wire, None, compressed).unwrap();
    assert!(result[0].address_control_compressed && result[0].protocol_compressed);
    assert!(ppp::encode(b"payload", 0xc021, compressed).is_err());
    for bit_order in [BitOrder::LsbFirst, BitOrder::MsbFirst] {
        let bits = settings(Transport::Bits { bit_order });
        let (data, count) = ppp::encode(b"\xff\xff\x7e", 0x21, bits).unwrap();
        let decoded = ppp::decode(&data, Some(count), bits).unwrap();
        assert_eq!(decoded[0].payload, b"\xff\xff\x7e");
        assert!(ppp::decode(&data, Some(count - 1), bits).is_err());
        assert!(
            ppp::decode(b"\x7e\xff\x7e", Some(24), bits)
                .unwrap_err()
                .message
                .contains("abort")
        );
    }
}

#[test]
fn sms_submit_deliver_and_header_fill_round_trip_exactly() {
    use cube_core::protocol::sms::{self, Options, UserData};
    let with_smsc = Options { smsc_present: true };
    let submit = hex::decode("0011000B916407281553F80000AA0AE8329BFD4697D9EC37").unwrap();
    let parsed = sms::decode(&submit, with_smsc).unwrap();
    assert_eq!(parsed.address.value, "46708251358");
    assert!(matches!(&parsed.user_data, UserData::Gsm7 { text } if text == "hellohello"));
    assert_eq!(sms::encode(&parsed, with_smsc).unwrap(), submit);
    let no_smsc = Options {
        smsc_present: false,
    };
    let deliver = hex::decode("00039121F3000842209200000023020041").unwrap();
    let parsed = sms::decode(&deliver, no_smsc).unwrap();
    assert!(matches!(&parsed.user_data, UserData::Ucs2 { text } if text == "A"));
    assert_eq!(sms::encode(&parsed, no_smsc).unwrap(), deliver);
    let udh = hex::decode("4100039121F300000805000301020182").unwrap();
    let parsed = sms::decode(&udh, no_smsc).unwrap();
    assert!(matches!(&parsed.user_data, UserData::Gsm7 { text } if text == "A"));
    assert_eq!(parsed.header.as_ref().unwrap()[0].data, [1, 2, 1]);
    assert_eq!(sms::encode(&parsed, no_smsc).unwrap(), udh);
    assert!(sms::decode(&udh[..udh.len() - 1], no_smsc).is_err());
    let mut invalid = submit;
    invalid[10] = 0x18;
    assert!(sms::decode(&invalid, with_smsc).is_err());
}

#[test]
fn sms_binary_user_data_and_batch_have_exact_limits() {
    use cube_core::protocol::sms::{self, Options, UserData};
    let options = Options {
        smsc_present: false,
    };
    let start = b"\x01\0\x03\x91\x21\xf3\0\x04";
    let input = [start.as_slice(), &[140], &[255; 140]].concat();
    let mut message = sms::decode(&input, options).unwrap();
    assert_eq!(sms::encode(&message, options).unwrap(), input);
    message.user_data = UserData::Octets {
        bytes: vec![255; 141],
    };
    assert!(sms::encode(&message, options).is_err());
    assert_eq!(
        sms::decode_batch(std::iter::repeat_n(input.as_slice(), 128), options)
            .unwrap()
            .0
            .len(),
        128
    );
    assert!(sms::decode_batch(std::iter::repeat_n(input.as_slice(), 129), options).is_err());
}
