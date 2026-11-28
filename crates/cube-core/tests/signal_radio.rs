use cube_core::operations::execution::{self, Budget};
use serde_json::{Value, json};

fn execute(id: &str, input: Value, options: Value) -> Value {
    execution::execute(id, 1, &json!({"input":input}), &options, Budget::default())
        .unwrap_or_else(|err| panic!("{id}: {err}"))
}

#[test]
fn bell_202_measures_independently_generated_uart() {
    let mut bits = vec![false];
    bits.extend((0..8).map(|i| 0xA5_u8 & (1 << i) != 0));
    bits.push(true);
    let rate = 9600.0;
    let mut phase: f64 = 0.43;
    let mut samples = Vec::new();
    for &bit in &bits {
        let step = std::f64::consts::TAU * (if bit { 1200.0 } else { 2200.0 }) / rate;
        for _ in 0..8 {
            samples.push(0.5 * phase.sin());
            phase += step;
        }
    }
    let output = execute(
        "audio.signal.bell202",
        json!({"real":samples}),
        json!({"sample_rate":rate,"framing":"uart_8n1"}),
    );
    assert_eq!(output["bytes"], json!({"base64":"pQ=="}));
    let symbols = output["output"]["symbols"].as_array().unwrap();
    assert_eq!(
        symbols
            .iter()
            .map(|symbol| symbol["bit"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        bits
    );
}

fn rtty_units(codes: &[u8]) -> Vec<bool> {
    let mut units = Vec::new();
    for code in codes {
        units.extend([false, false]);
        for bit in 0..5 {
            units.extend([code & (1 << bit) != 0; 2]);
        }
        units.extend([true, true, true]);
    }
    units
}

#[test]
fn rtty_tracks_letter_and_figure_shifts_and_requires_fractional_stop() {
    let mut units = rtty_units(&[3, 27, 23, 31, 3]);
    let output = execute(
        "audio.signal.rtty",
        json!({"half_symbols":units}),
        json!({"polarity":"normal","decode_ita2":true}),
    );
    assert_eq!(output["output"]["text"]["text"], "A1A");
    assert_eq!(output["output"]["text"]["final_shift"], "letters");
    units.pop();
    let output = execute(
        "audio.signal.rtty",
        json!({"half_symbols":units}),
        json!({"polarity":"normal","decode_ita2":true}),
    );
    assert_eq!(
        output["output"]["frames"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()["status"],
        "incomplete"
    );
}

#[test]
fn sstv_short_capture_is_explicitly_incomplete() {
    for mode in ["robot36", "martin_m1", "scottie_s1"] {
        let output = execute(
            "audio.signal.sstv",
            json!({"base64":"AAA="}),
            json!({"sample_rate":8000,"mode":mode,"header":"omitted"}),
        );
        assert_eq!(output["output"]["status"], "incomplete");
        assert!(output.get("image").is_none());
    }
}

#[test]
fn bell_202_includes_complete_symbol_at_a_floored_rational_boundary() {
    let rate = 8000.0;
    let samples: Vec<_> = (0..6)
        .map(|i| (std::f64::consts::TAU * 1200.0 * f64::from(i) / rate + 0.3).cos())
        .collect();
    let output = execute(
        "audio.signal.bell202",
        json!({"real":samples}),
        json!({"sample_rate":rate,"start_frame":40}),
    );
    let symbols = output["output"]["symbols"].as_array().unwrap();
    assert_eq!(symbols.len(), 1);
    assert_eq!(symbols[0]["bit"], true);
    assert_eq!(symbols[0]["end_sample"], 46);
}

#[test]
fn rtty_accepts_rational_half_symbols_and_explicit_reverse_polarity() {
    let units = rtty_units(&[3, 27, 24]);
    for (rate, polarity, mark, space) in [
        (8000, "normal", 2125.0, 2295.0),
        (11025, "reverse", 2295.0, 2125.0),
    ] {
        let mut samples = vec![0.125; 3];
        let mut phase: f64 = 0.1;
        let mut previous = 0;
        for (index, &bit) in units.iter().enumerate() {
            let end = (index + 1) * rate * 11 / 1000;
            let radians = std::f64::consts::TAU * if bit { mark } else { space } / rate as f64;
            for _ in previous..end {
                samples.push(phase.sin() * 0.5);
                phase += radians;
            }
            previous = end;
        }
        let result = execute(
            "audio.signal.rtty",
            json!({"real":samples}),
            json!({"sample_rate":rate,"symbol_start":3,"polarity":polarity,"decode_ita2":true}),
        );
        assert_eq!(result["output"]["text"]["text"], "A9");
        assert_eq!(result["output"]["symbols"][0]["start_sample"], 3);
        assert_eq!(
            result["output"]["symbols"].as_array().unwrap().len(),
            units.len()
        );
    }
}
