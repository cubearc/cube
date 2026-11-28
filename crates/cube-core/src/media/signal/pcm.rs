//! Explicit floating PCM channel transforms and opt-in integer quantization.
use super::{MIB, finite, invalid};
use crate::{
    errors::OperationError,
    media::{pcm::Samples, spectrum},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub(super) const MAX_FRAMES: usize = MIB;
const MID_SIDE: &str = "audio.signal.mid_side";
const PHASE: &str = "audio.signal.phase_invert";

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Planar {
    #[schemars(range(min = 1))]
    pub sample_rate: u32,
    pub start_frame: u64,
    #[schemars(length(min = 1, max = 32))]
    pub channels: Vec<Vec<f64>>,
}

impl Planar {
    pub(super) fn shape(
        &self,
        operation: &'static str,
        total_limit: usize,
    ) -> Result<usize, OperationError> {
        if self.sample_rate == 0 || !(1..=32).contains(&self.channels.len()) {
            return Err(invalid(
                operation,
                "planar PCM needs a positive rate and 1..=32 ordered channels",
            ));
        }
        let frames = self.channels[0].len();
        if frames > MAX_FRAMES || frames > total_limit / self.channels.len() {
            return Err(spectrum::limit(
                operation,
                "planar PCM exceeds the frame or sample budget",
            ));
        }
        self.start_frame
            .checked_add(frames as u64)
            .ok_or_else(|| invalid(operation, "PCM frame range overflows"))?;
        for channel in &self.channels {
            if channel.len() != frames {
                return Err(invalid(
                    operation,
                    "all planar channels must have the same frame count",
                ));
            }
            finite(operation, channel)?;
        }
        Ok(frames)
    }

    /// Normalize the explicitly selected PCM channels in their current order.
    pub fn from_pcm(samples: &Samples) -> Self {
        Self {
            sample_rate: samples.format().sample_rate,
            start_frame: samples.start_frame(),
            channels: (0..samples.channels().len())
                .map(|channel| spectrum::channel(samples, channel))
                .collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Quantization {
    NearestEven,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Clip {
    #[default]
    Error,
    Saturate,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Export {
    pub bits_per_sample: u16,
    pub quantization: Quantization,
    #[serde(default)]
    pub clip: Clip,
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Stereo,
    MidSide,
    SameOrder,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub audio: Planar,
    pub layout: Layout,
    pub clipped: Option<usize>,
}

pub struct Conversion {
    pub report: Report,
    pub interleaved_pcm: Option<Vec<u8>>,
}

fn quantize(
    operation: &'static str,
    audio: &Planar,
    export: Export,
) -> Result<(Vec<u8>, usize), OperationError> {
    let width = match export.bits_per_sample {
        8 | 16 | 24 | 32 => usize::from(export.bits_per_sample / 8),
        _ => {
            return Err(spectrum::invalid(
                operation,
                "bits_per_sample must be 8, 16, 24 or 32",
            ));
        }
    };
    let frames = audio.channels[0].len();
    let byte_count = frames * audio.channels.len() * width;
    if byte_count > 8 * MIB {
        return Err(spectrum::limit(operation, "PCM export would exceed 8 MiB"));
    }
    let mut bytes = Vec::with_capacity(byte_count);
    let mut clipped = 0;
    let scale = f64::from(1_u32 << (export.bits_per_sample - 1));
    for frame in 0..frames {
        for channel in &audio.channels {
            let value = match export.quantization {
                Quantization::NearestEven => (channel[frame] * scale).round_ties_even(),
            };
            if value < -scale || value > scale - 1.0 {
                if let Clip::Error = export.clip {
                    return Err(invalid(operation, "PCM conversion clips a channel sample"));
                }
                clipped += 1;
            }
            let value = value.clamp(-scale, scale - 1.0) as i32;
            if width == 1 {
                bytes.push((value + 128) as u8);
            } else {
                bytes.extend_from_slice(&value.to_le_bytes()[..width]);
            }
        }
    }
    Ok((bytes, clipped))
}

fn report(
    operation: &'static str,
    audio: Planar,
    layout: Layout,
    export: Option<Export>,
) -> Result<Conversion, OperationError> {
    let (interleaved_pcm, clipped) = match export {
        Some(settings) => {
            let (data, count) = quantize(operation, &audio, settings)?;
            (Some(data), Some(count))
        }
        None => (None, None),
    };
    Ok(Conversion {
        report: Report {
            audio,
            layout,
            clipped,
        },
        interleaved_pcm,
    })
}

/// Convert left/right to normalized mid/side, or invert that map when requested.
pub fn mid_side(
    input: &Planar,
    direction: super::fourier::Direction,
    export: Option<Export>,
) -> Result<Conversion, OperationError> {
    let frames = input.shape(MID_SIDE, 2 * MIB)?;
    let [left, right] = input.channels.as_slice() else {
        return Err(invalid(
            MID_SIDE,
            "mid-side conversion requires exactly two ordered channels",
        ));
    };
    let (scale, layout) = match direction {
        super::fourier::Direction::Forward => (0.5, Layout::MidSide),
        super::fourier::Direction::Inverse => (1.0, Layout::Stereo),
    };
    let (mut first, mut second) = (Vec::with_capacity(frames), Vec::with_capacity(frames));
    for (a, b) in left.iter().zip(right) {
        first.push(a * scale + b * scale);
        second.push(a * scale - b * scale);
    }
    finite(MID_SIDE, &first)?;
    finite(MID_SIDE, &second)?;
    report(
        MID_SIDE,
        Planar {
            sample_rate: input.sample_rate,
            start_frame: input.start_frame,
            channels: vec![first, second],
        },
        layout,
        export,
    )
}

/// Invert selected channels after integer PCM normalization.
pub fn invert(input: &Planar, export: Option<Export>) -> Result<Conversion, OperationError> {
    input.shape(PHASE, 2 * MIB)?;
    let channels = input
        .channels
        .iter()
        .map(|values| values.iter().map(|value| -*value).collect())
        .collect();
    report(
        PHASE,
        Planar {
            sample_rate: input.sample_rate,
            start_frame: input.start_frame,
            channels,
        },
        Layout::SameOrder,
        export,
    )
}
