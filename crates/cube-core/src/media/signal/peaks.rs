//! Deterministic bounded peak selection with explicit plateau and distance rules.
use super::{MIB, SAMPLE_LIMIT, finite, invalid};
use crate::{errors::OperationError, media::spectrum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::BTreeSet};

const OP: &str = "audio.signal.peaks";

fn one() -> usize {
    1
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub minimum_height: Option<f64>,
    #[serde(default = "one")]
    #[schemars(range(min = 1))]
    pub minimum_distance: usize,
    #[schemars(range(min = 0.0))]
    pub minimum_prominence: Option<f64>,
    #[schemars(range(min = 1, max = 4095))]
    pub prominence_window: Option<usize>,
}

impl Options {
    fn validate(self) -> Result<(), OperationError> {
        if self.minimum_distance == 0
            || self.minimum_height.is_some_and(|v| !v.is_finite())
            || self
                .minimum_prominence
                .is_some_and(|v| !v.is_finite() || v < 0.0 || self.prominence_window.is_none())
            || self
                .prominence_window
                .is_some_and(|v| !(1..=4095).contains(&v))
        {
            return Err(spectrum::invalid(
                OP,
                "invalid threshold, distance or prominence window",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Peak {
    pub index: usize,
    pub plateau_start: usize,
    pub plateau_end: usize,
    pub amplitude: f64,
    pub prominence: Option<f64>,
}

fn candidates(input: &[f64], threshold: Option<f64>) -> Result<Vec<Peak>, OperationError> {
    let mut peaks = Vec::new();
    let mut start = 0;
    while start < input.len() {
        let amplitude = input[start];
        let end = start
            + 1
            + input[start + 1..]
                .iter()
                .take_while(|next| **next == amplitude)
                .count();
        if start > 0
            && end < input.len()
            && input[start - 1] < amplitude
            && input[end] < amplitude
            && threshold.is_none_or(|v| amplitude >= v)
        {
            if peaks.len() == 65_536 {
                return Err(spectrum::limit(OP, "more than 65536 peak candidates"));
            }
            peaks.push(Peak {
                index: start + (end - start - 1) / 2,
                plateau_start: start,
                plateau_end: end,
                amplitude,
                prominence: None,
            });
        }
        start = end;
    }
    Ok(peaks)
}

fn side_min(samples: impl Iterator<Item = f64>, radius: usize, peak: f64) -> f64 {
    samples
        .take(radius)
        .take_while(|sample| *sample <= peak)
        .fold(peak, f64::min)
}

fn calculate_prominence(input: &[f64], peak: &Peak, radius: usize) -> Result<f64, OperationError> {
    let left = side_min(
        input[..peak.index].iter().rev().copied(),
        radius,
        peak.amplitude,
    );
    let right = side_min(
        input[peak.index + 1..].iter().copied(),
        radius,
        peak.amplitude,
    );
    let result = peak.amplitude - left.max(right);
    if result.is_finite() {
        Ok(result)
    } else {
        Err(invalid(OP, "peak prominence overflowed"))
    }
}

fn rank(left: &Peak, right: &Peak) -> Ordering {
    if right.amplitude == left.amplitude {
        left.index.cmp(&right.index)
    } else {
        right.amplitude.total_cmp(&left.amplitude)
    }
}

fn distance_filter(candidates: Vec<Peak>, distance: usize) -> Vec<Peak> {
    let mut indices = BTreeSet::new();
    let mut selected = Vec::new();
    for peak in candidates {
        let range =
            peak.index.saturating_sub(distance - 1)..=peak.index.saturating_add(distance - 1);
        if indices.range(range).next().is_none() {
            indices.insert(peak.index);
            selected.push(peak);
        }
    }
    selected.sort_unstable_by_key(|peak| peak.index);
    selected
}

/// Select local maxima and return retained peak coordinates in ascending order.
pub fn select(input: &[f64], options: Options) -> Result<Vec<Peak>, OperationError> {
    options.validate()?;
    if input.len() > SAMPLE_LIMIT {
        return Err(spectrum::limit(OP, "peak input exceeds 262144 values"));
    }
    finite(OP, input)?;
    let mut candidates = candidates(input, options.minimum_height)?;
    let charged =
        input.len() + candidates.len() * (2 * options.prominence_window.unwrap_or(0) + 128);
    if charged > 16 * MIB {
        return Err(spectrum::limit(
            OP,
            "peak search exceeds the precharged visit and comparison budget",
        ));
    }
    if let Some(window) = options.prominence_window {
        for peak in &mut candidates {
            peak.prominence = Some(calculate_prominence(input, peak, window)?);
        }
        if let Some(min) = options.minimum_prominence {
            candidates.retain(|peak| peak.prominence.is_some_and(|value| value >= min));
        }
    }
    candidates.sort_unstable_by(rank);
    Ok(distance_filter(candidates, options.minimum_distance))
}
