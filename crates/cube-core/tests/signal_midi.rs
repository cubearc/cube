use cube_core::operations::execution::{self, Budget};
use serde_json::{Value, json};

fn invoke(id: &str, input: Value, p: Value) -> execution::Result<Value> {
    execution::execute(id, 1, &json!({"input":input}), &p, Budget::default())
}

#[test]
fn parses_exact_offsets_ticks_and_track_running_status() {
    let source = hex("4d546864000000060000000101e04d54726b0000000c00903c4083603c0000ff2f00");
    let report = invoke("midi.smf.parse", source, json!({})).unwrap();
    let track = &report["output"]["tracks"][0];
    assert_eq!(track["events"][0]["offset"], 22);
    assert_eq!(track["events"][1]["tick"], 480);
    assert_eq!(
        track["events"][1]["message"],
        json!({"kind":"channel","status":144,"running_status":true,"data":[60,0]})
    );
    assert!(invoke("midi.vlq.decode", hex("8000"), json!({})).is_err());
    let vlq = invoke("midi.vlq.decode", hex("8360ff"), json!({})).unwrap();
    assert_eq!(vlq["output"], json!({"value":480,"consumed":2}));
    assert_eq!(
        invoke("midi.vlq.encode", json!(480), json!({})).unwrap()["output"],
        hex("8360")
    );
}

fn hex(hex: &str) -> Value {
    json!({"base64":cube_core::encoding::base64_encode(&cube_core::encoding::hex_decode(hex).unwrap())})
}

#[test]
fn exact_tempo_includes_same_tick_last_and_drop_frame_rounding() {
    let report=invoke("midi.time.convert",json!({
        "source":{"division":{"kind":"ppqn","ticks_per_quarter":480},"tempos":[{"tick":480,"microseconds_per_quarter":600000},{"tick":480,"microseconds_per_quarter":800000}]},
        "queries":[{"kind":"tick","tick":960},{"kind":"time","microseconds":{"numerator":"1300000","denominator":"1"}}]
    }),json!({})).unwrap();
    assert_eq!(
        report["output"]["answers"][0]["microseconds"],
        json!({"numerator":"1300000","denominator":"1"})
    );
    assert_eq!(report["output"]["answers"][1]["tick"], 960);
    let report=invoke("midi.time.convert",json!({
        "source":{"division":{"kind":"smpte","frames_per_second":29,"ticks_per_frame":80},"tempos":[]},
        "queries":[{"kind":"tick","tick":2400000}]
    }),json!({})).unwrap();
    assert_eq!(
        report["output"]["answers"][0]["microseconds"],
        json!({"numerator":"1001000000","denominator":"1"})
    );
}

#[test]
fn pitch_percussion_and_frets_keep_explicit_numbering() {
    let p = invoke(
        "midi.pitch.map",
        json!({"kind":"note","note":69}),
        json!({}),
    )
    .unwrap();
    assert_eq!(p["output"]["frequency_hz"], 440.0);
    assert_eq!(p["output"]["pitch_class"], 9);
    let drum = invoke(
        "midi.percussion.lookup",
        json!({"channel":10,"note":38}),
        json!({}),
    )
    .unwrap();
    assert_eq!(drum["output"]["instrument"], "Acoustic Snare");
    assert_eq!(
        invoke(
            "midi.guitar.fret",
            json!({"string":2,"fret":3,"tuning":[40,45,50,55,59,64]}),
            json!({})
        )
        .unwrap()["output"]["note"],
        48
    );
}
