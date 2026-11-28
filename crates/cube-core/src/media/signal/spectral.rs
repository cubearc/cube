//! Windowed measurements and fixed pitch/Mel-band projections of real signals.
use super::{
    MIB, cosine, finite,
    fourier::{FrameAxes, Frames, Windowing},
    invalid, rate,
};
use crate::{
    errors::OperationError,
    media::spectrum::{self, Window},
};
use rustfft::num_complex::Complex64;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const FEATURES: &str = "audio.signal.features";
const MEL: &str = "audio.signal.mel";
const MFCC: &str = "audio.signal.mfcc";
const CHROMA: &str = "audio.signal.chroma";

#[derive(Debug, Serialize, JsonSchema)]
pub struct Feature {
    pub rms: f64,
    pub zero_crossing_rate: f64,
    pub spectral_centroid_hz: Option<f64>,
    pub spectral_flux: f64,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Features {
    pub sample_rate: f64,
    #[serde(flatten)]
    pub axes: FrameAxes,
    pub features: Vec<Feature>,
}

fn crossings(frame: &[f64], length: usize) -> f64 {
    let mut negative = false;
    let mut changes = 0;
    for (index, value) in frame.iter().enumerate() {
        if *value != 0.0 {
            let next = *value < 0.0;
            changes += usize::from(next != negative && index != 0);
            negative = next;
        }
    }
    changes as f64 / (length - 1).max(1) as f64
}

fn weight(size: usize, index: usize) -> f64 {
    if index == 0 || (size.is_multiple_of(2) && index == size / 2) {
        1.0
    } else {
        2.0
    }
}

fn feature_frame(
    frame: &[f64],
    bins: &[Complex64],
    window_sum: f64,
    rate: f64,
    previous: &mut Option<Vec<f64>>,
) -> Result<Feature, OperationError> {
    let size = bins.len();
    let rms = (frame.iter().map(|v| v * v).sum::<f64>() / size as f64).sqrt();
    let mut magnitudes: Vec<_> = bins[..=size / 2]
        .iter()
        .enumerate()
        .map(|(index, value)| {
            if window_sum == 0.0 {
                0.0
            } else {
                weight(size, index) * (value.norm() / window_sum)
            }
        })
        .collect();
    let total: f64 = magnitudes.iter().sum();
    finite(FEATURES, &[rms, total])?;
    let centroid = if total == 0.0 {
        None
    } else {
        magnitudes.iter_mut().for_each(|v| *v /= total);
        Some(
            magnitudes
                .iter()
                .enumerate()
                .map(|(index, value)| value * (index as f64 / size as f64))
                .sum::<f64>()
                * rate,
        )
    };
    let spectral_flux = previous.as_ref().map_or(0.0, |prior| {
        magnitudes
            .iter()
            .zip(prior)
            .map(|(now, before)| (now - before).max(0.0).powi(2))
            .sum::<f64>()
            .sqrt()
    });
    *previous = Some(magnitudes);
    Ok(Feature {
        rms,
        zero_crossing_rate: crossings(frame, size),
        spectral_centroid_hz: centroid,
        spectral_flux,
    })
}

/// Measure unwindowed RMS and zero crossings plus peak-amplitude spectral change.
pub fn features(
    samples: &[f64],
    sample_rate: f64,
    start_frame: u64,
    options: Windowing,
) -> Result<Features, OperationError> {
    let frames = Frames::new(FEATURES, samples, sample_rate, start_frame, options)?;
    let bins = options.fft_size / 2 + 1;
    frames.check(bins + 4, 2 * options.fft_size + 3 * bins, 8 * MIB)?;
    let axes = frames.axes()?;
    let mut features = Vec::with_capacity(frames.count);
    let mut previous = None;
    frames.visit(|_, frame, bins, sum| {
        features.push(feature_frame(frame, bins, sum, sample_rate, &mut previous)?);
        Ok(())
    })?;
    Ok(Features {
        sample_rate,
        axes,
        features,
    })
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Matrix {
    pub profile: &'static str,
    pub sample_rate: f64,
    #[serde(flatten)]
    pub axes: FrameAxes,
    pub matrix: Vec<Vec<f64>>,
}

fn powers(operation: &'static str, values: &[Complex64]) -> Result<Vec<f64>, OperationError> {
    let size = values.len();
    let result: Vec<_> = values[..=size / 2]
        .iter()
        .enumerate()
        .map(|(index, value)| (value.norm_sqr() / size as f64) * weight(size, index))
        .collect();
    finite(operation, &result)?;
    Ok(result)
}

#[derive(Clone, Copy, Debug)]
pub struct Mel {
    pub bands: usize,
    pub minimum_hz: f64,
    pub maximum_hz: Option<f64>,
    pub coefficients: Option<usize>,
}

fn edge_frequencies(
    operation: &'static str,
    rate: f64,
    options: Mel,
) -> Result<Vec<f64>, OperationError> {
    let minimum = options.minimum_hz;
    let maximum = options.maximum_hz.unwrap_or(rate / 2.0);
    if !(20..=128).contains(&options.bands)
        || !minimum.is_finite()
        || !maximum.is_finite()
        || minimum < 0.0
        || maximum <= minimum
        || maximum > rate / 2.0
    {
        return Err(spectrum::invalid(
            operation,
            "Mel needs 20..=128 bands and 0 <= minimum_hz < maximum_hz <= Nyquist",
        ));
    }
    // The factor 2595/ln(10) cancels when interpolating on the HTK Mel axis.
    let lower = (minimum / 700.0).ln_1p();
    let upper = (maximum / 700.0).ln_1p();
    let mut edges: Vec<_> = (0..=options.bands + 1)
        .map(|i| {
            700.0 * (lower + (upper - lower) * (i as f64 / (options.bands + 1) as f64)).exp_m1()
        })
        .collect();
    edges[0] = minimum;
    edges[options.bands + 1] = maximum;
    if edges
        .windows(2)
        .any(|pair| !pair[0].is_finite() || pair[1] <= pair[0])
    {
        return Err(invalid(
            operation,
            "Mel filter edges must be strictly increasing",
        ));
    }
    Ok(edges)
}

fn mel_weights(frames: &Frames<'_>, edges: &[f64]) -> Vec<Vec<f64>> {
    let size = frames.options.fft_size;
    let frequencies = (0..=size / 2).map(|bin| (bin as f64 / size as f64) * frames.sample_rate);
    edges
        .windows(3)
        .map(|edge| {
            frequencies
                .clone()
                .map(|freq| {
                    ((freq - edge[0]) / (edge[1] - edge[0]))
                        .min((edge[2] - freq) / (edge[2] - edge[1]))
                        .max(0.0)
                })
                .collect()
        })
        .collect()
}

/// Return HTK Mel power, or orthonormal DCT-II of floored natural log Mel power.
pub fn mel(
    samples: &[f64],
    sample_rate: f64,
    start_frame: u64,
    mut window: Windowing,
    settings: Mel,
) -> Result<Matrix, OperationError> {
    let operation = if settings.coefficients.is_some() {
        MFCC
    } else {
        MEL
    };
    spectrum::validate_size(window.fft_size, operation)?;
    window.window = Window::Hann;
    let frames = Frames::new(operation, samples, sample_rate, start_frame, window)?;
    let edges = edge_frequencies(operation, sample_rate, settings)?;
    let width = settings.coefficients.unwrap_or(settings.bands);
    if width == 0 || width > settings.bands {
        return Err(spectrum::invalid(
            operation,
            "coefficient count must be in 1..=bands",
        ));
    }
    let bins = window.fft_size / 2 + 1;
    let filter_cost = settings.bands * bins;
    let dct_cost = settings
        .coefficients
        .map_or(0, |_| super::fourier::estimate(2 * settings.bands));
    frames.check(
        width.max(bins),
        filter_cost + dct_cost + bins,
        16 * MIB - filter_cost,
    )?;
    let axes = frames.axes()?;
    let mut matrix: Vec<_> = (0..width)
        .map(|_| Vec::with_capacity(frames.count))
        .collect();
    if frames.count > 0 {
        let filters = mel_weights(&frames, &edges);
        let mut dct = settings
            .coefficients
            .map(|_| cosine::Axis::new(settings.bands, cosine::Direction::Dct2))
            .transpose()?;
        frames.visit(|_, _, spectrum, _| {
            let powers = powers(operation, spectrum)?;
            let mut row: Vec<f64> = filters
                .iter()
                .map(|filter| {
                    filter
                        .iter()
                        .zip(&powers)
                        .map(|(weight, value)| weight * value)
                        .sum()
                })
                .collect();
            finite(operation, &row)?;
            if let Some(dct) = &mut dct {
                row.iter_mut()
                    .for_each(|value| *value = value.max(1e-12).ln());
                dct.apply(&mut row)?;
            }
            for (column, value) in matrix.iter_mut().zip(row) {
                column.push(value);
            }
            Ok(())
        })?;
    }
    let profile = if settings.coefficients.is_some() {
        "htk-mfcc-v1"
    } else {
        "htk-mel-power-v1"
    };
    Ok(Matrix {
        profile,
        sample_rate,
        axes,
        matrix,
    })
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Normalize {
    #[default]
    None,
    L1,
}

/// Sum one-sided power into twelve nearest-semitone pitch classes.
pub fn chroma(
    samples: &[f64],
    sample_rate: f64,
    start_frame: u64,
    mut window: Windowing,
    reference_hz: f64,
    normalization: Normalize,
) -> Result<Matrix, OperationError> {
    spectrum::validate_size(window.fft_size, CHROMA)?;
    let reference = rate(CHROMA, reference_hz)?.log2();
    window.window = Window::Hann;
    let frames = Frames::new(CHROMA, samples, sample_rate, start_frame, window)?;
    let bins = window.fft_size / 2 + 1;
    frames.check(bins.max(12), 4 * bins + 12, 16 * MIB)?;
    let axes = frames.axes()?;
    let mapping: Vec<_> = (0..bins)
        .map(|bin| {
            let frequency = (bin as f64 / window.fft_size as f64) * sample_rate;
            (frequency >= 16.3516).then(|| {
                let note = 69.0 + 12.0 * (frequency.log2() - reference);
                ((note - 0.5).ceil() as i64).rem_euclid(12) as usize
            })
        })
        .collect();
    let mut matrix: Vec<_> = (0..12).map(|_| Vec::with_capacity(frames.count)).collect();
    frames.visit(|_, _, spectrum, _| {
        let power = powers(CHROMA, spectrum)?;
        let mut classes = [0.0; 12];
        for (class, value) in mapping.iter().zip(power) {
            if let Some(index) = class {
                classes[*index] += value;
            }
        }
        finite(CHROMA, &classes)?;
        if let Normalize::L1 = normalization {
            let total = classes.iter().sum::<f64>();
            finite(CHROMA, &[total])?;
            if total != 0.0 {
                classes.iter_mut().for_each(|value| *value /= total);
            }
        }
        for (column, value) in matrix.iter_mut().zip(classes) {
            column.push(value);
        }
        Ok(())
    })?;
    Ok(Matrix {
        profile: "stft12-equaltemper-v1",
        sample_rate,
        axes,
        matrix,
    })
}
