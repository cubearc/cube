//! Explicit zero-offset or caller-aligned offline FSK and start-stop framing.
use super::{MIB, SAMPLE_LIMIT, finite, goertzel, invalid};
use crate::{encoding::ita2, errors::OperationError, media::spectrum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

const BELL: &str = "audio.signal.bell202";
const RTTY: &str = "audio.signal.rtty";

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BellFraming {
    #[default]
    Bits,
    #[serde(rename = "uart_8n1")]
    Uart8n1,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Normal,
    Reverse,
}

#[derive(Serialize, JsonSchema)]
pub struct Symbol {
    pub index: usize,
    pub start_sample: Option<u64>,
    pub end_sample: Option<u64>,
    pub bit: Option<bool>,
    pub mark_power: Option<f64>,
    pub space_power: Option<f64>,
    pub confidence: Option<f64>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Decoded,
    Uncertain,
    FramingError,
    Incomplete,
}

#[derive(Serialize, JsonSchema)]
pub struct Frame {
    pub start_unit: usize,
    pub end_unit: usize,
    pub status: Status,
    pub value: Option<u8>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: &'static str,
    pub sample_rate: Option<u32>,
    pub unit_rate_numerator: u32,
    pub unit_rate_denominator: u32,
    pub symbols: Vec<Symbol>,
    pub frames: Vec<Frame>,
    pub text: Option<ita2::Decoded>,
}

struct Tone {
    radians: f64,
    cos2: f64,
    sin2: f64,
    cross: f64,
    det: f64,
}

impl Tone {
    fn new(length: usize, frequency: f64, rate: u32) -> Self {
        let radians = TAU * (frequency / f64::from(rate));
        let (mut cos2, mut sin2, mut cross) = (0.0, 0.0, 0.0);
        for index in 0..length {
            let (s, c) = (radians * index as f64).sin_cos();
            cos2 += c * c;
            sin2 += s * s;
            cross += s * c;
        }
        Self {
            radians,
            cos2,
            sin2,
            cross,
            det: cos2 * sin2 - cross * cross,
        }
    }

    fn fitted_power(&self, samples: &[f64]) -> f64 {
        let value = goertzel::dtft(samples, self.radians);
        let (c, s) = (value.re, -value.im);
        (c * c * self.sin2 + s * s * self.cos2 - 2.0 * c * s * self.cross) / self.det
    }
}

struct Clock {
    numerator: u32,
    denominator: u32,
}

struct Receiver {
    operation: &'static str,
    clock: Clock,
    mark: f64,
    space: f64,
}

fn sample_rate(operation: &'static str, rate: f64) -> Result<u32, OperationError> {
    if !(8000.0..=384000.0).contains(&rate) || rate.fract() != 0.0 {
        Err(spectrum::invalid(
            operation,
            "FSK needs an integer sample rate in 8000..=384000",
        ))
    } else {
        Ok(rate as u32)
    }
}

fn decision(
    operation: &'static str,
    samples: &[f64],
    models: &[Tone; 2],
) -> Result<(f64, f64, f64, Option<bool>), OperationError> {
    let energy = samples.iter().map(|v| v * v).sum::<f64>();
    let mark = models[0].fitted_power(samples);
    let space = models[1].fitted_power(samples);
    finite(operation, &[energy, mark, space])?;
    let (mark, space) = (mark.max(0.0), space.max(0.0));
    let best = mark.max(space);
    let confidence = if best == 0.0 {
        0.0
    } else {
        (mark - space).abs() / best
    };
    let bit = (energy > 1e-8 * samples.len() as f64 && best >= 0.6 * energy && confidence >= 0.15)
        .then_some(mark > space);
    Ok((mark, space, confidence, bit))
}

impl Receiver {
    fn symbols(
        &self,
        input: &[f64],
        rate: u32,
        origin: u64,
        offset: usize,
    ) -> Result<Vec<Symbol>, OperationError> {
        if input.len() > SAMPLE_LIMIT || input.len() as u64 > u64::from(rate) * 30 {
            return Err(spectrum::limit(
                self.operation,
                "FSK exceeds 30 seconds or 262144 samples",
            ));
        }
        if offset > input.len() {
            return Err(invalid(
                self.operation,
                "symbol_start is outside the sample selection",
            ));
        }
        origin
            .checked_add(input.len() as u64)
            .ok_or_else(|| invalid(self.operation, "sample origin overflows"))?;
        if !self.mark.is_finite()
            || !self.space.is_finite()
            || self.mark <= 0.0
            || self.space <= 0.0
            || self.mark >= f64::from(rate) / 2.0
            || self.space >= f64::from(rate) / 2.0
        {
            return Err(spectrum::invalid(
                self.operation,
                "both FSK tones must lie strictly between DC and Nyquist",
            ));
        }
        let interval = u64::from(rate) * u64::from(self.clock.denominator);
        let unit = u64::from(self.clock.numerator);
        // Include the final unit when its integer-floor boundary is the input end.
        let count = (((input.len() - offset + 1) as u64 * unit - 1) / interval) as usize;
        if count > 65_536 || (input.len() - offset) * 6 + count > 16 * MIB {
            return Err(spectrum::limit(
                self.operation,
                "FSK exceeds the symbol or work limit",
            ));
        }
        finite(self.operation, input)?;
        let initial = (interval / unit) as usize;
        let models = [initial, initial + 1].map(|size| {
            [
                Tone::new(size, self.mark, rate),
                Tone::new(size, self.space, rate),
            ]
        });
        let at = |index: usize| offset + (index as u64 * interval / unit) as usize;
        (0..count)
            .map(|index| {
                let start = at(index);
                let end = at(index + 1);
                let (mark, space, confidence, bit) = decision(
                    self.operation,
                    &input[start..end],
                    &models[end - start - initial],
                )?;
                Ok(Symbol {
                    index,
                    start_sample: Some(origin + start as u64),
                    end_sample: Some(origin + end as u64),
                    bit,
                    mark_power: Some(mark),
                    space_power: Some(space),
                    confidence: Some(confidence),
                })
            })
            .collect()
    }
}

fn same_bit(slice: &[Symbol]) -> Option<bool> {
    let bit = slice.first()?.bit?;
    slice
        .iter()
        .all(|symbol| symbol.bit == Some(bit))
        .then_some(bit)
}

fn frame(
    symbols: &[Symbol],
    start: usize,
    scale: usize,
    data_bits: usize,
    stop_units: usize,
) -> Frame {
    let expected = scale * (data_bits + 1) + stop_units;
    let end = (start + expected).min(symbols.len());
    let incomplete = || Frame {
        start_unit: start,
        end_unit: end,
        status: Status::Incomplete,
        value: None,
    };
    if end - start != expected {
        return incomplete();
    }
    let samples = &symbols[start..end];
    let data = &samples[scale..scale * (data_bits + 1)];
    let bits = data
        .chunks_exact(scale)
        .enumerate()
        .try_fold(0_u8, |value, (index, group)| {
            same_bit(group).map(|bit| value | (u8::from(bit) << index))
        });
    let (status, value) = match (
        same_bit(&samples[..scale]),
        bits,
        same_bit(&samples[scale * (data_bits + 1)..]),
    ) {
        (Some(false), Some(value), Some(true)) => (Status::Decoded, Some(value)),
        (_, None, _) | (None, _, _) | (_, _, None) => (Status::Uncertain, None),
        _ => (Status::FramingError, None),
    };
    Frame {
        start_unit: start,
        end_unit: end,
        status,
        value,
    }
}

fn frames(symbols: &[Symbol], scale: usize, data_bits: usize, stop_units: usize) -> Vec<Frame> {
    let mut start = 0;
    let mut result = Vec::new();
    while start < symbols.len() {
        match symbols[start].bit {
            Some(true) => start += 1,
            Some(false) | None => {
                let candidate = frame(symbols, start, scale, data_bits, stop_units);
                start = candidate.end_unit;
                result.push(candidate);
            }
        }
    }
    result
}

pub struct BellResult {
    pub report: Report,
    pub bytes: Option<Vec<u8>>,
}

/// Bell 202 1200-baud mark/space evidence at a caller-aligned first symbol boundary.
pub fn bell202(
    samples: &[f64],
    rate: f64,
    origin: u64,
    offset: usize,
    framing: BellFraming,
) -> Result<BellResult, OperationError> {
    let rate = sample_rate(BELL, rate)?;
    let receiver = Receiver {
        operation: BELL,
        clock: Clock {
            numerator: 1200,
            denominator: 1,
        },
        mark: 1200.0,
        space: 2200.0,
    };
    let symbols = receiver.symbols(samples, rate, origin, offset)?;
    let frames = match framing {
        BellFraming::Bits => Vec::new(),
        BellFraming::Uart8n1 => frames(&symbols, 1, 8, 1),
    };
    let bytes = if frames.is_empty() {
        None
    } else {
        frames.iter().map(|frame| frame.value).collect()
    };
    Ok(BellResult {
        report: Report {
            profile: "bell202-aligned-v1",
            sample_rate: Some(rate),
            unit_rate_numerator: 1200,
            unit_rate_denominator: 1,
            symbols,
            frames,
            text: None,
        },
        bytes,
    })
}

#[derive(Clone, Copy)]
pub struct RttyOptions {
    pub mark_hz: f64,
    pub polarity: Polarity,
    pub decode_ita2: bool,
    pub initial_shift: ita2::Shift,
}

fn rtty_report(
    symbols: Vec<Symbol>,
    rate: Option<u32>,
    options: RttyOptions,
) -> Result<Report, OperationError> {
    let frames = frames(&symbols, 2, 5, 3);
    let text = options
        .decode_ita2
        .then(|| {
            ita2::decode(
                &frames.iter().map(|frame| frame.value).collect::<Vec<_>>(),
                options.initial_shift,
            )
        })
        .transpose()?;
    Ok(Report {
        profile: "rtty-ita2-500-11-v1",
        sample_rate: rate,
        unit_rate_numerator: 1000,
        unit_rate_denominator: 11,
        symbols,
        frames,
        text,
    })
}

/// Decode 500/11 baud RTTY from caller-aligned mono audio with an explicit polarity.
pub fn rtty(
    samples: &[f64],
    rate: f64,
    origin: u64,
    offset: usize,
    options: RttyOptions,
) -> Result<Report, OperationError> {
    let rate = sample_rate(RTTY, rate)?;
    let (mark, space) = match options.polarity {
        Polarity::Normal => (options.mark_hz, options.mark_hz + 170.0),
        Polarity::Reverse => (options.mark_hz + 170.0, options.mark_hz),
    };
    let receiver = Receiver {
        operation: RTTY,
        clock: Clock {
            numerator: 1000,
            denominator: 11,
        },
        mark,
        space,
    };
    rtty_report(
        receiver.symbols(samples, rate, origin, offset)?,
        Some(rate),
        options,
    )
}

/// Frame already observed logical half-symbols, preserving unknown decisions.
pub fn rtty_half_symbols(
    input: &[Option<bool>],
    options: RttyOptions,
) -> Result<Report, OperationError> {
    if input.len() > 65_536 {
        return Err(spectrum::limit(RTTY, "RTTY exceeds 65536 half-symbols"));
    }
    let symbols = input
        .iter()
        .copied()
        .enumerate()
        .map(|(index, bit)| Symbol {
            index,
            bit,
            start_sample: None,
            end_sample: None,
            mark_power: None,
            space_power: None,
            confidence: None,
        })
        .collect();
    rtty_report(symbols, None, options)
}
