use cube_core::{
    encoding::base64_encode,
    operations::execution::{self, Budget, Failure},
};
use serde_json::{Value, json};

fn run(input: Value, options: Value) -> Result<Value, Failure> {
    execution::execute(
        "symbol.keyboard.decode",
        1,
        &input,
        &options,
        Budget::default(),
    )
}
fn ps2(data: &[u8], raw: bool) -> Result<Value, Failure> {
    run(
        json!({"data":{"base64":base64_encode(data)}}),
        json!({"profile":"ps2_set2","allow_unknown":raw}),
    )
}

#[test]
fn keyboard_sequences_preserve_action_offsets_and_raw_code_bytes() {
    let codes = [
        0x1c, 0xf0, 0x1c, 0xe0, 0x12, 0xe0, 0x7c, 0xe0, 0xf0, 0x7c, 0xe0, 0xf0, 0x12, 0xe1, 0x14,
        0x77, 0xe1, 0xf0, 0x14, 0xf0, 0x77,
    ];
    let answer = ps2(&codes, false).unwrap();
    let events = answer["report"]["events"].as_array().unwrap();
    assert_eq!(events.len(), 5);
    assert_eq!(events[0]["key"], "A");
    assert_eq!(events[1]["action"], "break");
    assert_eq!(events[2]["raw_hex"], "e012e07c");
    assert_eq!(events[3]["offset"], 7);
    assert_eq!(events[4]["action"], "pulse");
    assert!(ps2(&codes[..20], true).is_err());
    assert!(ps2(&[0x00], false).is_err());
    assert_eq!(
        ps2(&[0x00], true).unwrap()["report"]["events"][0]["action"],
        "unknown"
    );
}

#[test]
fn hid_keyboard_page_uses_exact_17_names_and_reports_reserved_ids_only_in_raw_mode() {
    let inputs = json!({"usages":[4,0xe4,0xa5]});
    assert!(run(inputs.clone(), json!({"profile":"usb_hid_1_7"})).is_err());
    let answer = run(
        inputs,
        json!({"profile":"usb_hid_1_7","allow_unknown":true}),
    )
    .unwrap();
    assert_eq!(answer["report"]["usages"][0]["name"], "Keyboard A");
    assert_eq!(
        answer["report"]["usages"][1]["name"],
        "Keyboard RightControl"
    );
    assert!(answer["report"]["usages"][2]["name"].is_null());
}
