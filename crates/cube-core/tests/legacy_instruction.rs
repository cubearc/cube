use cube_core::{
    encoding::base64_encode,
    operations::execution::{self, Budget, Failure},
};
use serde_json::{Value, json};

fn decode(data: &[u8], profile: &str, origin: u32) -> Result<Value, Failure> {
    execution::execute(
        "binary.instruction.decode",
        1,
        &json!({"input":{"base64":base64_encode(data)}}),
        &json!({"profile":profile,"origin":origin}),
        Budget::default(),
    )
}

#[test]
fn nmos_6502_data_is_disassembled_with_exact_offsets() {
    let value = decode(
        &[0xa9, 0x25, 0xd0, 0xfc, 0x02, 0x4c, 0x34],
        "nmos_6502",
        0x1000,
    )
    .unwrap();
    let list = &value["report"]["instructions"];
    assert_eq!(list[0]["mnemonic"], "LDA");
    assert_eq!(
        list[0]["operands"][0],
        json!({"kind":"immediate","value":37,"bits":8})
    );
    assert_eq!(list[1]["operands"][0]["target"], 4096);
    assert_eq!(list[2]["status"], "invalid");
    assert_eq!(list[3]["status"], "truncated");
    assert_eq!(list[3]["raw_hex"], "4c34");
}

#[test]
fn original_68000_rejects_later_extensions_and_reports_truncation() {
    let result = decode(
        &[0x70, 0xff, 0x4e, 0x71, 0x4e, 0x74, 0x4e, 0xb9, 0x01, 0x02],
        "mc68000",
        0x1000,
    )
    .unwrap();
    let list = &result["report"]["instructions"];
    assert_eq!(list[0]["mnemonic"], "MOVEQ");
    assert_eq!(
        list[0]["operands"][0],
        json!({"kind":"immediate","value":-1,"bits":8})
    );
    assert_eq!(list[1]["mnemonic"], "NOP");
    assert_eq!(list[2]["status"], "invalid");
    assert_eq!(list[3]["status"], "truncated");
    assert_eq!(list[3]["length"], 4);
    assert!(decode(&[0x4e, 0x71], "mc68000", 1).is_err());
}
