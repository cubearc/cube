//! Generalized single-frequency DTFT with phase and amplitude evidence.
use super::{MIB, SAMPLE_LIMIT, finite, fourier::ComplexSample, invalid, mono_pcm, rate};
use crate::{
    errors::OperationError,
    media::{
        pcm::Samples,
        spectrum::{self, Window},
    },
};
use rustfft::num_complex::Complex64;
use schemars::JsonSchema;
use serde::Serialize;
use std::f64::consts::{PI, TAU};

const OP: &str = "audio.signal.goertzel";

#[derive(Debug, Serialize, JsonSchema)]
pub struct Bin {
    pub frequency_hz: f64,
    pub value: ComplexSample,
    pub magnitude: f64,
    pub peak_amplitude: f64,
    pub amplitude_scale: f64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Measurements {
    pub sample_rate: f64,
    pub samples: usize,
    pub window: Window,
    pub bins: Vec<Bin>,
}

pub(super) fn dtft(samples: &[f64], radians: f64) -> Complex64 {
    if radians == 0.0 {
        return Complex64::new(samples.iter().sum(), 0.0);
    }
    if radians == PI {
        let real = samples
            .iter()
            .enumerate()
            .map(|(index, value)| if index % 2 == 0 { *value } else { -*value })
            .sum();
        return Complex64::new(real, 0.0);
    }
    let coefficient = 2.0 * radians.cos();
    let (mut previous, mut before_previous) = (0.0, 0.0);
    for sample in samples {
        let state = sample + coefficient * previous - before_previous;
        (previous, before_previous) = (state, previous);
    }
    let end = Complex64::new(previous, 0.0) - Complex64::from_polar(before_previous, -radians);
    end * Complex64::from_polar(1.0, -radians * (samples.len() - 1) as f64)
}

/// Measure ordered frequencies in the closed interval from DC to Nyquist.
pub fn measure(
    samples: &[f64],
    sample_rate: f64,
    frequencies_hz: &[f64],
    window: Window,
) -> Result<Measurements, OperationError> {
    let sample_rate = rate(OP, sample_rate)?;
    let length = samples.len();
    if length == 0 {
        return Err(invalid(OP, "Goertzel requires a nonempty signal"));
    }
    if length > SAMPLE_LIMIT
        || frequencies_hz.len() > 256
        || frequencies_hz.len() > 16 * MIB / length
    {
        return Err(spectrum::limit(
            OP,
            "Goertzel exceeds the sample, frequency or visit limit",
        ));
    }
    let nyquist = sample_rate / 2.0;
    if frequencies_hz
        .iter()
        .any(|f| !f.is_finite() || *f < 0.0 || *f > nyquist)
    {
        return Err(
            spectrum::invalid(OP, "frequencies must be finite from DC to Nyquist")
                .parameter("frequencies_hz"),
        );
    }
    finite(OP, samples)?;
    let weighted: Vec<_> = samples
        .iter()
        .enumerate()
        .map(|(i, sample)| sample * window.weight(i, length))
        .collect();
    let bins = frequencies_hz
        .iter()
        .copied()
        .map(|frequency_hz| {
            let value = dtft(&weighted, TAU * (frequency_hz / sample_rate));
            let magnitude = value.norm();
            let amplitude_scale = if frequency_hz == 0.0 || frequency_hz == nyquist {
                1.0
            } else {
                2.0
            } / length as f64;
            if !magnitude.is_finite() || !(magnitude * amplitude_scale).is_finite() {
                return Err(invalid(OP, "Goertzel produced a nonfinite measurement"));
            }
            Ok(Bin {
                frequency_hz,
                value: value.into(),
                magnitude,
                peak_amplitude: magnitude * amplitude_scale,
                amplitude_scale,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Measurements {
        sample_rate,
        samples: length,
        window,
        bins,
    })
}

/// Measure one explicitly selected PCM channel using its recorded sample rate.
pub fn measure_pcm(
    samples: &Samples,
    frequencies_hz: &[f64],
    window: Window,
) -> Result<Measurements, OperationError> {
    measure(
        &mono_pcm(OP, samples)?,
        f64::from(samples.format().sample_rate),
        frequencies_hz,
        window,
    )
}
