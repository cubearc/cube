use cube_core::{
    encoding::base64_encode,
    operations::execution::{self, Budget, Failure},
};
use serde_json::{Value, json};

fn run(op: &str, inputs: Value, params: Value) -> Result<Value, Failure> {
    execution::execute(op, 1, &inputs, &params, Budget::default())
}

fn bin(data: &[u8]) -> Value {
    json!({"base64":base64_encode(data)})
}

#[test]
fn apple_and_commodore_share_line_framing_with_distinct_keyword_tables() {
    for (profile, print, opts) in [
        (
            "commodore_v2",
            0x99,
            json!({"profile":"commodore_v2","prg_wrapper":true}),
        ),
        (
            "applesoft",
            0xba,
            json!({"profile":"applesoft","load_address":2049}),
        ),
    ] {
        let expected = [
            0x0d, 8, 10, 0, print, b'"', b'R', b'E', b'M', b'"', b':', 0, 0, 0,
        ];
        let mut bytes = if profile == "commodore_v2" {
            vec![1, 8]
        } else {
            Vec::new()
        };
        bytes.extend_from_slice(&expected);
        let out = run(
            "file.linked_basic.encode",
            json!({"text":"10 PRINT\"REM\":"}),
            opts.clone(),
        )
        .unwrap();
        assert_eq!(out["output"], bin(&bytes));
        let parsed = run(
            "file.linked_basic.decode",
            json!({"input":out["output"]}),
            opts.clone(),
        )
        .unwrap();
        assert_eq!(parsed["report"]["listing"], "10 PRINT\"REM\":\n");
        assert_eq!(parsed["report"]["lines"][0]["lexemes"][1]["kind"], "quote");
        bytes[if profile == "commodore_v2" { 2 } else { 0 }] = 0xff;
        assert!(
            run(
                "file.linked_basic.decode",
                json!({"input":bin(&bytes)}),
                opts
            )
            .is_err()
        );
    }
}

#[test]
fn linked_basic_keeps_high_bytes_inside_data_and_rem_as_raw_evidence() {
    let input = [
        0x0d, 8, 10, 0, 0x83, b'"', 0xff, b'"', b':', 0x8f, 0xff, 0, 0, 0,
    ];
    let op = "file.linked_basic.decode";
    let result = run(
        op,
        json!({"input":bin(&input)}),
        json!({"profile":"commodore_v2"}),
    )
    .unwrap();
    assert!(!result["report"]["listing_exact"].as_bool().unwrap());
    assert_eq!(result["report"]["lines"][0]["raw_hex"], "8322ff223a8fff");
}

#[test]
fn atari_basic_save_pointers_and_bcd_are_checked() {
    let mut input = Vec::new();
    for pointer in [0_u16, 256, 257, 258, 266, 281, 281] {
        input.extend_from_slice(&pointer.to_le_bytes());
    }
    input.extend([0xc1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    input.extend([
        10, 0, 15, 15, 0x36, 0x80, 0x2d, 0x0e, 0x40, 0x10, 0, 0, 0, 0, 0x16,
    ]);
    let op = "file.atari_basic.inspect";
    let result = run(
        op,
        json!({"input":bin(&input)}),
        json!({"profile":"revision_c"}),
    )
    .unwrap();
    assert_eq!(result["report"]["listing"], "10 A=10\n");
    assert_eq!(result["report"]["variables"][0]["name"], "A");
    input[33] = 0xfa;
    assert!(
        run(
            op,
            json!({"input":bin(&input)}),
            json!({"profile":"revision_b"})
        )
        .is_err()
    );
}

#[test]
fn linked_basic_terminal_word_must_fit_both_bytes_at_16_bit_origin() {
    for profile in ["applesoft", "commodore_v2"] {
        for address in [65534, 65535] {
            let options = json!({"profile":profile,"load_address":address});
            let encoded = run(
                "file.linked_basic.encode",
                json!({"text":""}),
                options.clone(),
            );
            let decoded = run(
                "file.linked_basic.decode",
                json!({"input":bin(&[0,0])}),
                options,
            );
            assert_eq!(encoded.is_ok(), address == 65534);
            assert_eq!(decoded.is_ok(), address == 65534);
        }
    }
}
