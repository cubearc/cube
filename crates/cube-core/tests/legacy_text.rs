use cube_core::{
    encoding::base64_encode,
    operations::execution::{self, Budget, Failure},
};
use serde_json::{Value, json};

fn bytes(data: &[u8]) -> Value {
    json!({"base64":base64_encode(data)})
}
fn execute(id: &str, input: Value, options: Value) -> Result<Value, Failure> {
    execution::execute(id, 1, &input, &options, Budget::default())
}

#[test]
fn petscii_shift_and_reverse_evidence_survives_exact_token_round_trip() {
    let data = bytes(&[0x41, 0x0e, 0x41, 0x12, 0xc1, 0x92, 0x8e, 0x0d]);
    let settings = json!({"profile":"petscii_upper_graphics"});
    let out = execute(
        "encoding.retro_text.decode",
        json!({"input":data}),
        settings.clone(),
    )
    .unwrap();
    assert_eq!(out["tokens"][0], json!({"byte":65,"kind":"text","flags":0}));
    assert_eq!(out["tokens"][1]["kind"], "shift");
    assert_eq!(out["tokens"][2]["flags"], 2);
    assert_eq!(out["tokens"][4]["flags"], 7);
    assert_eq!(out["tokens"][7]["kind"], "control");
    assert_eq!(
        execute(
            "encoding.retro_text.encode",
            json!({"tokens":out["tokens"]}),
            settings
        )
        .unwrap()["output"],
        data
    );
}

#[test]
fn retro_profiles_keep_high_bits_and_unmappable_characters_explicit() {
    for (profile, raw) in [
        ("atascii", vec![0x41, 0x9b, 0x42]),
        ("apple_ii_text", vec![0xc1, 0x8d, 0xc2]),
    ] {
        let options = json!({"profile":profile});
        let out = execute(
            "encoding.retro_text.encode",
            json!({"text":"A\nB"}),
            options.clone(),
        )
        .unwrap();
        assert_eq!(out["output"], bytes(&raw));
        assert_eq!(
            execute(
                "encoding.retro_text.decode",
                json!({"input":out["output"]}),
                options.clone()
            )
            .unwrap()["text"],
            "A\nB"
        );
        assert!(execute("encoding.retro_text.encode", json!({"text":"α"}), options).is_err());
    }
    let result = execute(
        "encoding.retro_text.decode",
        json!({"input":bytes(&[0xc1,0x9b])}),
        json!({"profile":"atascii"}),
    )
    .unwrap();
    assert_eq!(result["tokens"][0]["flags"], 5);
    assert_eq!(result["tokens"][1]["flags"], 1);
    assert!(result["text"].is_null());
}

#[test]
fn escp_bit_image_keeps_escape_and_nul_bytes_inside_payload() {
    let source = bytes(&[0x1b, b'@', b'A', 0x1b, b'*', 32, 1, 0, 0x1b, 0, 0x1b, 0x0a]);
    let id = "file.escp.inspect";
    let settings = json!({"profile":"escp2_24_pin"});
    let result = execute(id, json!({"input":source}), settings.clone()).unwrap();
    assert_eq!(
        result["report"]["tokens"][2]["payload"],
        json!({"offset":8,"length":3})
    );
    assert_eq!(result["report"]["tokens"][3]["kind"], "control");
    assert!(
        execute(
            id,
            json!({"input":bytes(&[0x1b,b'*',32,1,0,0x1b,0])}),
            settings.clone()
        )
        .is_err()
    );
    assert!(execute(id, json!({"input":bytes(&[0x1b,b'(',32,1,0])}), settings).is_err());
}

#[test]
fn ibm_029_card_masks_and_padding_are_explicit() {
    let encoded = execute(
        "symbol.punch_card.encode",
        json!({"cards":["A0+"]}),
        json!({"profile":"ibm_029"}),
    )
    .unwrap();
    assert_eq!(encoded["cards"], json!([[2304, 512, 2058]]));
    let settings = json!({"profile":"hollerith_numeric","standard_width":true,"pad_spaces":true});
    let result = execute("symbol.punch_card.encode", json!({"cards":["9"]}), settings).unwrap();
    assert_eq!(result["cards"][0].as_array().unwrap().len(), 80);
    assert_eq!(result["cards"][0][0], 1);
    assert_eq!(result["cards"][0][79], 0);
    assert!(
        execute(
            "symbol.punch_card.decode",
            json!({"cards":[[2304]]}),
            json!({"profile":"hollerith_numeric"})
        )
        .is_err()
    );
}

#[test]
fn apple_monitor_retains_low_byte_inverse_and_flashing_classes() {
    let result = execute(
        "encoding.retro_text.decode",
        json!({"input":bytes(&[0x01,0x41,0xc1])}),
        json!({"profile":"apple_ii_text"}),
    )
    .unwrap();
    assert_eq!(
        result["tokens"],
        json!([
            {"byte":1,"kind":"inverse","flags":4},
            {"byte":65,"kind":"flashing","flags":0},
            {"byte":193,"kind":"text","flags":1}
        ])
    );
}
