use cube_core::operations::execution::{self, Budget};
use serde_json::{Value, json};

fn run(operation: &str, input: Value, parameters: Value) -> Value {
    execution::execute(
        operation,
        1,
        &json!({"input": input}),
        &parameters,
        Budget::default(),
    )
    .expect(operation)
}

fn close(actual: &Value, expected: f64) {
    let actual = actual.as_f64().expect("numeric result");
    assert!((actual - expected).abs() <= 1e-10, "{actual} vs {expected}");
}

#[test]
fn fourier_nonpower_agrees_with_an_independent_sum_and_inverts() {
    let samples = json!({"real": [0, 1, 0]});
    let forward = json!({"direction": "forward", "sample_rate": 9});
    for operation in ["audio.signal.fft", "audio.signal.dft"] {
        let result = run(operation, samples.clone(), forward.clone());
        let output = &result["output"];
        let root = 3_f64.sqrt() / 2.0;
        for (bin, (re, im)) in [(1.0, 0.0), (-0.5, -root), (-0.5, root)]
            .into_iter()
            .enumerate()
        {
            close(&output["values"][bin]["re"], re);
            close(&output["values"][bin]["im"], im);
        }
        assert_eq!(output["frequencies_hz"], json!([0.0, 3.0, -3.0]));
        let inverse = run(
            operation,
            json!({"complex": output["values"]}),
            json!({"direction": "inverse"}),
        );
        for (index, value) in [0.0, 1.0, 0.0].into_iter().enumerate() {
            close(&inverse["output"]["values"][index]["re"], value);
            close(&inverse["output"]["values"][index]["im"], 0.0);
        }
    }
}

#[test]
fn cosine_transform_matches_direct_sums_and_rectangular_inverse() {
    let samples = [1.0, -2.0, 0.5, 3.0, 0.0, -1.0];
    let forward = run(
        "audio.signal.dct",
        json!(samples),
        json!({"rows":2,"columns":3}),
    );
    let values = &forward["output"]["values"];
    let alpha = |k, n: usize| (if k == 0 { 1.0 } else { 2.0 } / n as f64).sqrt();
    for y in 0..2 {
        for x in 0..3 {
            let expected = samples
                .iter()
                .enumerate()
                .map(|(index, sample)| {
                    let row = index / 3;
                    let col = index % 3;
                    sample
                        * (std::f64::consts::PI * (row as f64 + 0.5) * y as f64 / 2.0).cos()
                        * (std::f64::consts::PI * (col as f64 + 0.5) * x as f64 / 3.0).cos()
                })
                .sum::<f64>()
                * alpha(y, 2)
                * alpha(x, 3);
            close(&values[y * 3 + x], expected);
        }
    }
    let inverse = run(
        "audio.signal.dct",
        values.clone(),
        json!({"direction":"dct3","rows":2,"columns":3}),
    );
    for (index, value) in samples.into_iter().enumerate() {
        close(&inverse["output"]["values"][index], value);
    }
}

#[test]
fn haar_preserves_orthonormal_coarse_to_fine_layout() {
    let samples = json!({"samples":[1, 1, -1, -1]});
    let forward = run("audio.signal.haar", samples, json!({"direction":"forward"}));
    let output = &forward["output"];
    assert_eq!(
        output["bands"],
        json!([
            {"kind":"approximation","level":2,"start":0,"end":1},
            {"kind":"detail","level":2,"start":1,"end":2},
            {"kind":"detail","level":1,"start":2,"end":4},
        ])
    );
    for (index, value) in [0.0, 2.0, 0.0, 0.0].into_iter().enumerate() {
        close(&output["values"][index], value);
    }
    let inverse = run(
        "audio.signal.haar",
        json!({"coefficients":output}),
        json!({"direction":"inverse"}),
    );
    for (index, value) in [1.0, 1.0, -1.0, -1.0].into_iter().enumerate() {
        close(&inverse["output"]["values"][index], value);
    }
}

#[test]
fn goertzel_agrees_with_off_bin_dtft_and_preserves_frequency_order() {
    let samples = [1.0, -0.25, 0.0, 0.25, 0.5];
    let frequencies = [0.0, 2.25, 8.0, 2.25];
    let report = run(
        "audio.signal.goertzel",
        json!({"real":samples}),
        json!({"sample_rate":16,"frequencies_hz":frequencies}),
    );
    for (index, frequency) in frequencies.into_iter().enumerate() {
        let output = &report["output"]["bins"][index];
        let (mut re, mut im) = (0.0, 0.0);
        for (sample, value) in samples.into_iter().enumerate() {
            let phase = std::f64::consts::TAU * frequency * sample as f64 / 16.0;
            re += value * phase.cos();
            im -= value * phase.sin();
        }
        close(&output["frequency_hz"], frequency);
        close(&output["value"]["re"], re);
        close(&output["value"]["im"], im);
    }
}

#[test]
fn peaks_choose_lower_plateau_midpoint_and_prefer_earlier_ties() {
    let report = run(
        "audio.signal.peaks",
        json!([0, 4, 4, 0, 4, 0, 2, 0]),
        json!({"minimum_distance":4,"minimum_prominence":1,"prominence_window":2}),
    );
    let peaks = report["output"].as_array().unwrap();
    assert_eq!(
        peaks
            .iter()
            .map(|peak| peak["index"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 6]
    );
    assert_eq!(peaks[0]["plateau_start"], 1);
    assert_eq!(peaks[0]["plateau_end"], 3);
    close(&peaks[0]["prominence"], 4.0);
}
