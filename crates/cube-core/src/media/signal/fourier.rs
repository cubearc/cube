//! Complex Fourier and finite-record analytic signals sharing the PCM FFT plan.
use super::{MIB, SAMPLE_LIMIT, finite, invalid, mono_pcm, rate};
use crate::{
    errors::OperationError,
    media::{
        pcm::Samples,
        spectrogram::FinalWindow,
        spectrum::{self, MAX_CELLS, MAX_FFT, Plan, Window},
    },
};
use rustfft::{FftDirection, num_complex::Complex64};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

const FFT: &str = "audio.signal.fft";
const DFT: &str = "audio.signal.dft";
const STFT: &str = "audio.signal.stft";
const HILBERT: &str = "audio.signal.hilbert";
const WORK: usize = 8 * MIB;
pub const MAX_DFT: usize = 256;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ComplexSample {
    pub re: f64,
    pub im: f64,
}

impl From<Complex64> for ComplexSample {
    fn from(value: Complex64) -> Self {
        Self {
            re: value.re,
            im: value.im,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Forward,
    Inverse,
}

impl From<Direction> for FftDirection {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Forward => Self::Forward,
            Direction::Inverse => Self::Inverse,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Normalization {
    None,
    Inverse,
    Ortho,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub direction: Direction,
    pub normalization: Option<Normalization>,
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub sample_rate: Option<f64>,
}

impl Options {
    fn normalization(self) -> Normalization {
        self.normalization.unwrap_or(match self.direction {
            Direction::Forward => Normalization::None,
            Direction::Inverse => Normalization::Inverse,
        })
    }

    fn scale(self, size: usize) -> f64 {
        match (self.normalization(), self.direction) {
            (Normalization::Inverse, Direction::Inverse) => 1.0 / size as f64,
            (Normalization::Ortho, _) => 1.0 / (size as f64).sqrt(),
            _ => 1.0,
        }
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Transform {
    pub values: Vec<ComplexSample>,
    pub frequencies_hz: Option<Vec<f64>>,
    pub direction: Direction,
    pub normalization: Normalization,
}

fn check_size(operation: &'static str, size: usize, max: usize) -> Result<(), OperationError> {
    if size == 0 {
        return Err(invalid(operation, "transform input must be nonempty"));
    }
    if size > max {
        return Err(spectrum::limit(
            operation,
            "transform exceeds the sample limit",
        ));
    }
    Ok(())
}

pub(super) fn estimate(size: usize) -> usize {
    if size.is_power_of_two() {
        size * (size.ilog2() as usize + 1)
    } else {
        // Bound the non-radix case by three transforms at convolution length.
        let convolution = (2 * size - 1).next_power_of_two();
        3 * convolution * (convolution.ilog2() as usize + 1)
    }
}

fn checked_complex(operation: &'static str, values: &[Complex64]) -> Result<(), OperationError> {
    if values
        .iter()
        .any(|value| !value.re.is_finite() || !value.im.is_finite())
    {
        Err(invalid(
            operation,
            "the transform produced a nonfinite value",
        ))
    } else {
        Ok(())
    }
}

fn finish(
    operation: &'static str,
    mut values: Vec<Complex64>,
    options: Options,
) -> Result<Transform, OperationError> {
    checked_complex(operation, &values)?;
    let length = values.len();
    let scale = options.scale(length);
    values.iter_mut().for_each(|value| *value *= scale);
    let frequencies_hz = options.sample_rate.map(|sample_rate| {
        (0..length)
            .map(|bin| {
                let signed = if bin < length.div_ceil(2) {
                    bin as f64
                } else {
                    bin as f64 - length as f64
                };
                (signed / length as f64) * sample_rate
            })
            .collect()
    });
    Ok(Transform {
        values: values.into_iter().map(Into::into).collect(),
        frequencies_hz,
        direction: options.direction,
        normalization: options.normalization(),
    })
}

fn fft_in_place(
    operation: &'static str,
    direction: Direction,
    values: &mut [Complex64],
) -> Result<(), OperationError> {
    Plan::new(
        values.len(),
        direction.into(),
        (32 * MIB) / (2 * size_of::<Complex64>()),
        operation,
    )?
    .process(values);
    checked_complex(operation, values)
}

fn check_input(
    operation: &'static str,
    values: &[Complex64],
    options: Options,
    max: usize,
) -> Result<(), OperationError> {
    check_size(operation, values.len(), max)?;
    if let Some(sample_rate) = options.sample_rate {
        rate(operation, sample_rate)?;
    }
    checked_complex(operation, values)
}

/// Compute an unshifted complex FFT. Forward uses a negative exponent.
pub fn fft(values: &[Complex64], options: Options) -> Result<Transform, OperationError> {
    check_input(FFT, values, options, MAX_FFT)?;
    if estimate(values.len()) > WORK {
        return Err(spectrum::limit(FFT, "FFT exceeds the work budget"));
    }
    let mut buffer = values.to_vec();
    fft_in_place(FFT, options.direction, &mut buffer)?;
    finish(FFT, buffer, options)
}

/// Bounded direct-sum DFT for small inputs. Uses the same normalization as FFT.
pub fn dft(values: &[Complex64], options: Options) -> Result<Transform, OperationError> {
    check_input(DFT, values, options, MAX_DFT)?;
    let length = values.len();
    let sign = match options.direction {
        Direction::Forward => -1.0,
        Direction::Inverse => 1.0,
    };
    let output = (0..length)
        .map(|bin| {
            values
                .iter()
                .enumerate()
                .map(|(i, value)| {
                    let phase = sign * TAU * ((i * bin) % length) as f64 / length as f64;
                    *value * Complex64::from_polar(1.0, phase)
                })
                .sum()
        })
        .collect();
    finish(DFT, output, options)
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Windowing {
    #[schemars(range(min = 8, max = 16384))]
    pub fft_size: usize,
    #[schemars(range(min = 1, max = 16384))]
    pub hop_size: usize,
    #[serde(default)]
    pub window: Window,
    #[serde(default)]
    pub final_window: FinalWindow,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ShortTime {
    pub sample_rate: f64,
    pub fft_size: usize,
    pub hop_size: usize,
    pub window: Window,
    pub final_window: FinalWindow,
    pub frame_starts: Vec<u64>,
    pub times_seconds: Vec<f64>,
    pub valid_frames: Vec<usize>,
    pub coefficients: Vec<Vec<ComplexSample>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FrameAxes {
    pub frame_starts: Vec<u64>,
    pub times_seconds: Vec<f64>,
    pub valid_frames: Vec<usize>,
}

pub(super) struct Frames<'a> {
    samples: &'a [f64],
    operation: &'static str,
    start_frame: u64,
    pub sample_rate: f64,
    pub options: Windowing,
    pub count: usize,
}

impl<'a> Frames<'a> {
    pub(super) fn new(
        operation: &'static str,
        samples: &'a [f64],
        sample_rate: f64,
        start_frame: u64,
        options: Windowing,
    ) -> Result<Self, OperationError> {
        let sample_rate = rate(operation, sample_rate)?;
        let size = options.fft_size;
        let hop = options.hop_size;
        if !(1..=MAX_FFT).contains(&size) || !(1..=size).contains(&hop) {
            return Err(spectrum::invalid(
                operation,
                "frame length must be 1..=16384 and hop in 1..=frame length",
            ));
        }
        if samples.len() > SAMPLE_LIMIT {
            return Err(spectrum::limit(operation, "input exceeds 262144 samples"));
        }
        start_frame
            .checked_add(samples.len() as u64)
            .ok_or_else(|| invalid(operation, "frame range overflows"))?;
        finite(operation, samples)?;
        let count = options.final_window.count(samples.len(), size, hop);
        Ok(Self {
            samples,
            operation,
            start_frame,
            sample_rate,
            options,
            count,
        })
    }

    pub fn check(
        &self,
        columns: usize,
        additional_work_per_frame: usize,
        work_limit: usize,
    ) -> Result<(), OperationError> {
        let total_per_frame = estimate(self.options.fft_size) + additional_work_per_frame;
        if self.count > MAX_CELLS / columns || self.count > work_limit / total_per_frame {
            return Err(spectrum::limit(
                self.operation,
                "frame analysis exceeds the retained cell or work limit",
            ));
        }
        Ok(())
    }

    fn source(&self, frame: usize) -> &'a [f64] {
        let start = frame * self.options.hop_size;
        &self.samples[start..(start + self.options.fft_size).min(self.samples.len())]
    }

    pub fn axes(&self) -> Result<FrameAxes, OperationError> {
        let frame_starts: Vec<_> = (0..self.count)
            .map(|frame| self.start_frame + (frame * self.options.hop_size) as u64)
            .collect();
        let times_seconds: Vec<_> = frame_starts
            .iter()
            .map(|frame| *frame as f64 / self.sample_rate)
            .collect();
        finite(self.operation, &times_seconds)?;
        Ok(FrameAxes {
            frame_starts,
            times_seconds,
            valid_frames: (0..self.count)
                .map(|frame| self.source(frame).len())
                .collect(),
        })
    }

    pub fn visit(
        &self,
        mut step: impl FnMut(usize, &[f64], &[Complex64], f64) -> Result<(), OperationError>,
    ) -> Result<(), OperationError> {
        if self.count == 0 {
            return Ok(());
        }
        let size = self.options.fft_size;
        let weights: Vec<_> = (0..size)
            .map(|i| self.options.window.weight(i, size))
            .collect();
        let window_sum = weights.iter().sum();
        let mut plan = Plan::new(
            size,
            FftDirection::Forward,
            8 * size.next_power_of_two(),
            self.operation,
        )?;
        let mut buffer = vec![Complex64::default(); size];
        for index in 0..self.count {
            let frame = self.source(index);
            for (i, (value, weight)) in buffer.iter_mut().zip(&weights).enumerate() {
                *value = Complex64::new(frame.get(i).copied().unwrap_or(0.0) * weight, 0.0);
            }
            plan.process(&mut buffer);
            checked_complex(self.operation, &buffer)?;
            step(index, frame, &buffer, window_sum)?;
        }
        Ok(())
    }
}

/// Return complex, unshifted bins at absolute window starts. Pad inserts zeros.
pub fn stft(
    samples: &[f64],
    sample_rate: f64,
    start_frame: u64,
    options: Windowing,
) -> Result<ShortTime, OperationError> {
    let size = options.fft_size;
    spectrum::validate_size(size, STFT)?;
    let frames = Frames::new(STFT, samples, sample_rate, start_frame, options)?;
    frames.check(size, 0, WORK)?;
    let FrameAxes {
        frame_starts,
        times_seconds,
        valid_frames,
    } = frames.axes()?;
    let mut coefficients = Vec::with_capacity(frames.count);
    frames.visit(|_, _, spectrum, _| {
        coefficients.push(spectrum.iter().copied().map(Into::into).collect());
        Ok(())
    })?;
    Ok(ShortTime {
        sample_rate,
        fft_size: size,
        hop_size: options.hop_size,
        window: options.window,
        final_window: options.final_window,
        frame_starts,
        times_seconds,
        valid_frames,
        coefficients,
    })
}

/// Take one explicitly selected PCM channel, preserving its sample rate and origin.
pub fn stft_pcm(samples: &Samples, options: Windowing) -> Result<ShortTime, OperationError> {
    stft(
        &mono_pcm(STFT, samples)?,
        f64::from(samples.format().sample_rate),
        samples.start_frame(),
        options,
    )
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Analytic {
    pub real: Vec<f64>,
    pub quadrature: Vec<f64>,
    pub envelope: Option<Vec<f64>>,
}

/// Analytic signal under periodic finite-record extension using the Hilbert FFT mask.
pub fn analytic(samples: &[f64], envelope: bool) -> Result<Analytic, OperationError> {
    let length = samples.len();
    check_size(HILBERT, length, MAX_FFT)?;
    if length == 1 {
        return Err(invalid(
            HILBERT,
            "analytic signal requires at least two samples",
        ));
    }
    if 2 * estimate(length) > WORK {
        return Err(spectrum::limit(
            HILBERT,
            "analytic signal exceeds the Fourier work limit",
        ));
    }
    finite(HILBERT, samples)?;
    let mut buffer: Vec<_> = samples
        .iter()
        .map(|sample| Complex64::new(*sample, 0.0))
        .collect();
    fft_in_place(HILBERT, Direction::Forward, &mut buffer)?;
    for bin in &mut buffer[1..length.div_ceil(2)] {
        *bin *= 2.0;
    }
    buffer[(length / 2 + 1)..].fill(Complex64::default());
    checked_complex(HILBERT, &buffer)?;
    fft_in_place(HILBERT, Direction::Inverse, &mut buffer)?;
    buffer.iter_mut().for_each(|value| *value /= length as f64);
    let envelope = envelope.then(|| buffer.iter().map(|value| value.norm()).collect::<Vec<_>>());
    if let Some(values) = &envelope {
        finite(HILBERT, values)?;
    }
    let (real, quadrature) = buffer.into_iter().map(|value| (value.re, value.im)).unzip();
    Ok(Analytic {
        real,
        quadrature,
        envelope,
    })
}
