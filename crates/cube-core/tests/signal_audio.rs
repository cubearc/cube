use cube_core::operations::execution::{self, Budget};
use serde_json::{Value, json};

fn apply(operation: &str, input: Value, parameters: Value) -> Value {
    execution::execute(
        operation,
        1,
        &json!({"input":input}),
        &parameters,
        Budget::default(),
    )
    .unwrap_or_else(|error| panic!("{operation}: {error}"))
}

fn near(value: &Value, expected: f64) {
    let value = value.as_f64().unwrap();
    assert!(
        (value - expected).abs() < 1e-10,
        "{value} versus {expected}"
    );
}

#[test]
fn stereo_mixes_and_restores_selected_channels() {
    let input = json!({"sample_rate":8000,"start_frame":20,"channels":[[1.0,-1.0],[0.0,0.5]]});
    let mixed = apply(
        "audio.signal.mid_side",
        json!({"planar":input}),
        json!({"direction":"forward"}),
    );
    let mid_side = &mixed["output"]["audio"];
    assert_eq!(mid_side["channels"], json!([[0.5, -0.25], [0.5, -0.75]]));
    assert_eq!(mixed["output"]["layout"], "mid_side");
    let restored = apply(
        "audio.signal.mid_side",
        json!({"planar":mid_side}),
        json!({"direction":"inverse"}),
    );
    assert_eq!(restored["output"]["audio"], input);
    let inverted = apply(
        "audio.signal.phase_invert",
        json!({"planar":input}),
        json!({"export":{"bits_per_sample":8,"quantization":"nearest_even","clip":"saturate"}}),
    );
    assert_eq!(
        inverted["output"]["audio"]["channels"],
        json!([[-1.0, 1.0], [-0.0, -0.5]])
    );
    assert_eq!(inverted["output"]["clipped"], 1);
    assert_eq!(inverted["pcm"], json!({"base64":"AID/QA=="}));
}

#[test]
fn resampling_has_exact_length_and_rejects_downsampled_out_of_band_tones() {
    let samples: Vec<f64> = (0..2049)
        .map(|i| (std::f64::consts::TAU * 0.375 * i as f64).sin())
        .collect();
    let output = apply(
        "audio.signal.resample",
        json!({"sample_rate":48000,"start_frame":0,"channels":[samples]}),
        json!({"target_rate":24000}),
    );
    assert_eq!(output["output"]["output_frames"], 1024);
    let converted = output["output"]["audio"]["channels"][0].as_array().unwrap();
    assert_eq!(converted.len(), 1024);
    assert!(
        converted[48..976]
            .iter()
            .all(|value| value.as_f64().unwrap().abs() < 0.005)
    );
}

#[test]
fn time_features_cover_silence_and_zero_crossing_rules() {
    let output = apply(
        "audio.signal.features",
        json!({"real":[0,0,0,0,0,-1,0,1]}),
        json!({"sample_rate":8,"fft_size":4,"hop_size":4,"window":"rectangular"}),
    );
    let frames = output["output"]["features"].as_array().unwrap();
    assert_eq!(frames[0]["spectral_centroid_hz"], Value::Null);
    near(&frames[0]["spectral_flux"], 0.0);
    near(&frames[1]["rms"], 0.5_f64.sqrt());
    near(&frames[1]["zero_crossing_rate"], 2.0 / 3.0);
    near(&frames[1]["spectral_centroid_hz"], 2.0);
    near(&frames[1]["spectral_flux"], 1.0);
}

#[test]
fn chroma_places_bin_centered_a_in_class_nine_and_mel_is_linear() {
    let samples: Vec<f64> = (0..8)
        .map(|i| (std::f64::consts::TAU * i as f64 / 8.0).cos())
        .collect();
    let input = json!({"real":samples});
    let chroma = apply(
        "audio.signal.chroma",
        input.clone(),
        json!({"sample_rate":3520,"fft_size":8,"hop_size":8,"normalization":"l1"}),
    );
    let bins = &chroma["output"]["matrix"];
    assert_eq!(bins.as_array().unwrap().len(), 12);
    assert!(bins[9][0].as_f64().unwrap() > 0.5);
    let mel = apply(
        "audio.signal.mel",
        input,
        json!({"sample_rate":3520,"fft_size":8,"hop_size":8,"bands":20}),
    );
    let matrix = mel["output"]["matrix"].as_array().unwrap();
    assert_eq!(matrix.len(), 20);
    assert!(matrix.iter().any(|row| row[0].as_f64().unwrap() > 0.0));
    assert!(matrix.iter().all(|row| row[0].as_f64().unwrap() >= 0.0));
}

#[test]
fn resampling_preserves_dc_and_uses_the_exact_fractional_origin() {
    let result = apply(
        "audio.signal.resample",
        json!({"sample_rate":44100,"start_frame":1,"channels":[vec![1.0;512]]}),
        json!({"target_rate":48000}),
    );
    let report = &result["output"];
    assert_eq!(report["source_rate"], 44100);
    assert_eq!(report["audio"]["start_frame"], 1);
    assert_eq!(report["start_remainder"], 3900);
    assert_eq!(report["input_frames"], 512);
    assert_eq!(report["output_frames"], 557);
    let output = report["audio"]["channels"][0].as_array().unwrap();
    for sample in &output[24..533] {
        near(sample, 1.0);
    }
}
