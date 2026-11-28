//! Power-of-two orthonormal Haar decomposition with explicit coefficient bands.
use super::{SAMPLE_LIMIT, finite, invalid};
use crate::{errors::OperationError, media::spectrum};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f64::consts::FRAC_1_SQRT_2;

const OP: &str = "audio.signal.haar";

#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BandKind {
    Approximation,
    Detail,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Band {
    pub kind: BandKind,
    pub level: u32,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coefficients {
    #[schemars(length(max = 262_144))]
    pub values: Vec<f64>,
    pub levels: u32,
    #[schemars(length(max = 19))]
    pub bands: Vec<Band>,
}

fn levels(length: usize, requested: Option<u32>) -> Result<u32, OperationError> {
    if length > SAMPLE_LIMIT {
        return Err(spectrum::limit(OP, "Haar exceeds 262144 values"));
    }
    if length < 2 || !length.is_power_of_two() {
        return Err(invalid(
            OP,
            "Haar requires a power-of-two length of at least two",
        ));
    }
    let max = length.ilog2();
    let count = requested.unwrap_or(max);
    if !(1..=max).contains(&count) {
        return Err(spectrum::invalid(OP, "levels must be in 1..=log2(length)").parameter("levels"));
    }
    Ok(count)
}

fn bands(length: usize, levels: u32) -> Vec<Band> {
    let mut result = vec![Band {
        kind: BandKind::Approximation,
        level: levels,
        start: 0,
        end: length >> levels,
    }];
    for level in (1..=levels).rev() {
        let start = length >> level;
        result.push(Band {
            kind: BandKind::Detail,
            level,
            start,
            end: 2 * start,
        });
    }
    result
}

/// Return one coarse approximation followed by detail bands ordered coarse to fine.
pub fn forward(
    input: &[f64],
    requested_levels: Option<u32>,
) -> Result<Coefficients, OperationError> {
    let levels = levels(input.len(), requested_levels)?;
    finite(OP, input)?;
    let mut values = input.to_vec();
    let mut scratch = vec![0.0; values.len()];
    for level in 0..levels {
        let length = values.len() >> level;
        let (low, high) = scratch[..length].split_at_mut(length / 2);
        for ((a, b), pair) in low
            .iter_mut()
            .zip(high)
            .zip(values[..length].as_chunks::<2>().0)
        {
            *a = (pair[0] + pair[1]) * FRAC_1_SQRT_2;
            *b = (pair[0] - pair[1]) * FRAC_1_SQRT_2;
        }
        finite(OP, &scratch[..length])?;
        values[..length].copy_from_slice(&scratch[..length]);
    }
    Ok(Coefficients {
        bands: bands(values.len(), levels),
        levels,
        values,
    })
}

/// Reconstruct samples from an explicitly supplied canonical band layout.
pub fn inverse(input: &Coefficients) -> Result<Vec<f64>, OperationError> {
    let levels = levels(input.values.len(), Some(input.levels))?;
    if input.bands != bands(input.values.len(), levels) {
        return Err(invalid(
            OP,
            "coefficient bands do not match the length and levels",
        ));
    }
    finite(OP, &input.values)?;
    let mut values = input.values.clone();
    let mut scratch = vec![0.0; values.len()];
    for level in (0..levels).rev() {
        let length = values.len() >> level;
        let (low, high) = values[..length].split_at(length / 2);
        for ((a, b), pair) in low
            .iter()
            .zip(high)
            .zip(scratch[..length].as_chunks_mut::<2>().0)
        {
            pair[0] = (a + b) * FRAC_1_SQRT_2;
            pair[1] = (a - b) * FRAC_1_SQRT_2;
        }
        finite(OP, &scratch[..length])?;
        values[..length].copy_from_slice(&scratch[..length]);
    }
    Ok(values)
}
