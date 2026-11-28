//! Symmetric zero-extended Blackman-windowed sinc with exact rational indexing.
use super::{
    MIB, invalid,
    pcm::{MAX_FRAMES, Planar},
};
use crate::{errors::OperationError, media::spectrum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

const OP: &str = "audio.signal.resample";
const ARRAY_SAMPLES: usize = 64 * MIB / size_of::<f64>();
const LOBES: f64 = 16.0;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[schemars(range(min = 1, max = 384000))]
    pub target_rate: u32,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub audio: Planar,
    pub source_rate: u32,
    pub input_frames: usize,
    pub output_frames: usize,
    pub start_remainder: u32,
    pub profile: &'static str,
}

struct Filter {
    cutoff: f64,
    half_width: i64,
}

impl Filter {
    fn new(source: u32, target: u32) -> Self {
        let cutoff = (f64::from(target) / f64::from(source)).min(1.0);
        Self {
            cutoff,
            half_width: (LOBES / cutoff).ceil() as i64,
        }
    }

    fn weight(&self, offset: f64) -> f64 {
        let phase = offset * self.cutoff;
        if phase.abs() >= LOBES {
            return 0.0;
        }
        let sinc = if phase == 0.0 {
            1.0
        } else {
            (PI * phase).sin() / (PI * phase)
        };
        let position = phase / LOBES;
        self.cutoff * sinc * (0.42 + 0.5 * (PI * position).cos() + 0.08 * (TAU * position).cos())
    }

    fn sample(
        &self,
        values: &[f64],
        numerator: u64,
        denominator: u64,
    ) -> Result<f64, OperationError> {
        let center = (numerator / denominator) as i64;
        let fraction = (numerator % denominator) as f64 / denominator as f64;
        let (mut total, mut weights) = (0.0, 0.0);
        for offset in -self.half_width..=self.half_width {
            let weight = self.weight(fraction - offset as f64);
            weights += weight;
            let index = center + offset;
            if let Ok(index) = usize::try_from(index)
                && let Some(value) = values.get(index)
            {
                total += value * weight;
            }
        }
        let output = total / weights;
        if output.is_finite() {
            Ok(output)
        } else {
            Err(invalid(OP, "resampling produced a nonfinite value"))
        }
    }
}

/// Resample to floor(frames * target/source) with a zero-delay symmetric kernel.
pub fn convert(input: &Planar, settings: Options) -> Result<Report, OperationError> {
    let frames = input.shape(OP, ARRAY_SAMPLES)?;
    let source = u64::from(input.sample_rate);
    let target = u64::from(settings.target_rate);
    if !(1..=384_000).contains(&source)
        || !(1..=384_000).contains(&target)
        || target * 16 < source
        || source * 16 < target
    {
        return Err(spectrum::invalid(
            OP,
            "rates must be 1..=384000 with ratio between 1/16 and 16",
        ));
    }
    let output_frames = (frames as u64 * target / source) as usize;
    let channels = input.channels.len();
    let filter = Filter::new(input.sample_rate, settings.target_rate);
    let taps = if source == target {
        1
    } else {
        2 * filter.half_width as usize + 1
    };
    if output_frames > MAX_FRAMES
        || frames + output_frames > ARRAY_SAMPLES / channels
        || output_frames > 32 * MIB / channels / taps
    {
        return Err(spectrum::limit(
            OP,
            "resampling exceeds the array or filter budget",
        ));
    }
    let origin = u128::from(input.start_frame) * u128::from(target);
    let start = u64::try_from(origin / u128::from(source))
        .map_err(|_| invalid(OP, "resampled origin overflows"))?;
    start
        .checked_add(output_frames as u64)
        .ok_or_else(|| invalid(OP, "resampled frame range overflows"))?;
    let converted = if source == target {
        input.channels.clone()
    } else {
        input
            .channels
            .iter()
            .map(|channel| {
                (0..output_frames)
                    .map(|frame| filter.sample(channel, frame as u64 * source, target))
                    .collect()
            })
            .collect::<Result<_, _>>()?
    };
    Ok(Report {
        audio: Planar {
            sample_rate: settings.target_rate,
            start_frame: start,
            channels: converted,
        },
        source_rate: input.sample_rate,
        input_frames: frames,
        output_frames,
        start_remainder: (origin % u128::from(source)) as u32,
        profile: "blackman16-zero-extension-v1",
    })
}
