//! Orthonormal cosine transforms via an even extension and the shared FFT.
use super::{MIB, finite, fourier, invalid};
use crate::{
    errors::OperationError,
    media::spectrum::{self, MAX_CELLS, MAX_FFT, Plan},
};
use rustfft::{FftDirection, num_complex::Complex64};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

const OP: &str = "audio.signal.dct";

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Dct2,
    Dct3,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default)]
    pub direction: Direction,
    #[schemars(range(min = 1, max = 256))]
    pub rows: Option<usize>,
    #[schemars(range(min = 1, max = 256))]
    pub columns: Option<usize>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Transform {
    pub values: Vec<f64>,
    pub direction: Direction,
    pub rows: Option<usize>,
    pub columns: Option<usize>,
}

fn alpha(index: usize, size: usize) -> f64 {
    ((if index == 0 { 1.0 } else { 2.0 }) / size as f64).sqrt()
}

pub(super) struct Axis {
    plan: Plan,
    buffer: Vec<Complex64>,
    rotation: Vec<Complex64>,
    direction: Direction,
}

impl Axis {
    pub(super) fn new(size: usize, direction: Direction) -> Result<Self, OperationError> {
        let fft_direction = match direction {
            Direction::Dct2 => FftDirection::Forward,
            Direction::Dct3 => FftDirection::Inverse,
        };
        let length = 2 * size;
        let plan = Plan::new(
            length,
            fft_direction,
            (8 * MIB) / size_of::<Complex64>(),
            OP,
        )?;
        let rotation = (0..size)
            .map(|index| Complex64::from_polar(1.0, PI * index as f64 / length as f64))
            .collect();
        Ok(Self {
            plan,
            buffer: vec![Complex64::default(); length],
            rotation,
            direction,
        })
    }

    pub(super) fn apply(&mut self, values: &mut [f64]) -> Result<(), OperationError> {
        let size = values.len();
        match self.direction {
            Direction::Dct2 => {
                for (index, value) in values.iter().copied().enumerate() {
                    self.buffer[index] = value.into();
                    self.buffer[2 * size - 1 - index] = value.into();
                }
                self.plan.process(&mut self.buffer);
                for (index, value) in values.iter_mut().enumerate() {
                    *value = (self.buffer[index] * self.rotation[index].conj()).re
                        * (0.5 * alpha(index, size));
                }
            }
            Direction::Dct3 => {
                self.buffer[0] = Complex64::new(2.0 * (values[0] / alpha(0, size)), 0.0);
                self.buffer[size] = Complex64::default();
                for (index, value) in values.iter().copied().enumerate().skip(1) {
                    let rotated = self.rotation[index] * (2.0 * (value / alpha(index, size)));
                    self.buffer[index] = rotated;
                    self.buffer[2 * size - index] = rotated.conj();
                }
                self.plan.process(&mut self.buffer);
                for (value, coefficient) in values.iter_mut().zip(&self.buffer) {
                    *value = coefficient.re / (2 * size) as f64;
                }
            }
        }
        if self
            .buffer
            .iter()
            .any(|c| !c.re.is_finite() || !c.im.is_finite())
        {
            return Err(invalid(
                OP,
                "cosine transform overflowed its Fourier work buffer",
            ));
        }
        finite(OP, values)
    }
}

fn shape(length: usize, options: Options) -> Result<(usize, usize), OperationError> {
    match (options.rows, options.columns) {
        (None, None) if (1..=MAX_FFT).contains(&length) => Ok((1, length)),
        (None, None) if length > MAX_FFT => {
            Err(spectrum::limit(OP, "DCT vector exceeds 16384 values"))
        }
        (Some(rows), Some(columns))
            if (1..=256).contains(&rows)
                && (1..=256).contains(&columns)
                && rows * columns == length =>
        {
            Ok((rows, columns))
        }
        _ => Err(invalid(
            OP,
            "supply a nonempty vector or both dimensions of the exact rectangular matrix",
        )),
    }
}

/// Apply DCT-II or its orthonormal transpose to a vector or row-major matrix.
pub fn transform(samples: &[f64], options: Options) -> Result<Transform, OperationError> {
    let (rows, columns) = shape(samples.len(), options)?;
    let work = rows * fourier::estimate(2 * columns) + columns * fourier::estimate(2 * rows);
    if work > 8 * MIB || samples.len() > MAX_CELLS {
        return Err(spectrum::limit(
            OP,
            "DCT exceeds the work or matrix cell limit",
        ));
    }
    finite(OP, samples)?;
    let mut values = samples.to_vec();
    if columns > 1 {
        let mut horizontal = Axis::new(columns, options.direction)?;
        for row in values.chunks_exact_mut(columns) {
            horizontal.apply(row)?;
        }
    }
    if rows > 1 {
        let mut vertical = Axis::new(rows, options.direction)?;
        let mut column = vec![0.0; rows];
        for index in 0..columns {
            for (row, sample) in column.iter_mut().enumerate() {
                *sample = values[row * columns + index];
            }
            vertical.apply(&mut column)?;
            for (row, sample) in column.iter().enumerate() {
                values[row * columns + index] = *sample;
            }
        }
    }
    Ok(Transform {
        values,
        direction: options.direction,
        rows: options.rows,
        columns: options.columns,
    })
}
