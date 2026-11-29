use cube_core::operations::execution::{self, Budget, Failure};
use serde_json::{Value, json};

fn run(id: &str, inputs: Value, parameters: Value) -> Result<Value, Failure> {
    execution::execute(id, 1, &inputs, &parameters, Budget::default())
}

#[test]
fn oem_controls_and_ebcdic_text_use_exact_code_page_mappings() {
    assert_eq!(
        run(
            "encoding.code_page.decode",
            json!({"input":{"base64":"AYI="}}),
            json!({"profile":"cp437"})
        )
        .unwrap(),
        json!({"output":"\u{1}é"})
    );
    assert_eq!(
        run(
            "encoding.code_page.encode",
            json!({"input":"AB 9"}),
            json!({"profile":"cp037"})
        )
        .unwrap(),
        json!({"output":{"base64":"wcJA+Q=="}})
    );
    assert!(
        run(
            "encoding.code_page.encode",
            json!({"input":"☺"}),
            json!({"profile":"cp437"})
        )
        .is_err()
    );
}

#[test]
fn ita2_tracks_shared_characters_and_switches_only_when_necessary() {
    let encoded = run("symbol.ita2.encode", json!({"text":"A 9\r\nA"}), json!({})).unwrap();
    assert_eq!(encoded["codes"], json!([3, 4, 27, 24, 8, 2, 31, 3]));
    assert_eq!(
        encoded["report"],
        json!({"text":"A 9\r\nA","initial_shift":"letters","final_shift":"letters","evidence":"TTFTTTLT"})
    );
    let decoded = run(
        "symbol.ita2.decode",
        json!({"codes":encoded["codes"]}),
        json!({}),
    )
    .unwrap();
    assert_eq!(decoded["report"], encoded["report"]);
    assert!(run("symbol.ita2.encode", json!({"text":"$"}), json!({})).is_err());
}

#[test]
fn ita2_packing_has_explicit_order_exact_bit_count_and_zero_padding() {
    for (order, expected) in [("lsb", "Y2M="), ("msb", "HvA=")] {
        let encoded = run(
            "symbol.ita2.encode",
            json!({"text":"A9"}),
            json!({"bit_order":order}),
        )
        .unwrap();
        assert_eq!(encoded["packed"], json!({"base64":expected}));
        assert_eq!(encoded["valid_bits"], 15);
        let decoded = run(
            "symbol.ita2.decode",
            json!({"data":encoded["packed"]}),
            json!({"packing":{"bit_order":order,"valid_bits":15}}),
        )
        .unwrap();
        assert_eq!(decoded["report"]["text"], "A9");
    }
    assert!(
        run(
            "symbol.ita2.decode",
            json!({"data":{"base64":"////"}}),
            json!({"packing":{"bit_order":"msb","valid_bits":15}})
        )
        .is_err()
    );
}
