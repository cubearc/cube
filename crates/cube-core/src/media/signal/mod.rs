//! Bounded offline transforms of explicit numeric signals and selected PCM.
pub mod cosine;
pub mod fourier;
pub mod goertzel;
pub mod haar;
pub mod pcm;
pub mod peaks;
pub mod profiles;
pub mod resample;
pub mod serial_fsk;
pub mod spectral;
pub mod sstv;

use super::{pcm::Samples, spectrum};
use crate::errors::{ErrorCode, OperationError};

const MIB: usize = 1 << 20;
const SAMPLE_LIMIT: usize = 262_144;

fn invalid(operation: &'static str, message: &'static str) -> OperationError {
    OperationError::new(ErrorCode::InvalidInput, message).operation(operation)
}

fn finite(operation: &'static str, values: &[f64]) -> Result<(), OperationError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(invalid(operation, "signal samples must be finite"))
    }
}

fn rate(operation: &'static str, value: f64) -> Result<f64, OperationError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(
            spectrum::invalid(operation, "sample_rate must be positive and finite")
                .parameter("sample_rate"),
        )
    }
}

pub(crate) fn mono_pcm(
    operation: &'static str,
    samples: &Samples,
) -> Result<Vec<f64>, OperationError> {
    if samples.channels().len() != 1 {
        return Err(invalid(operation, "select exactly one PCM channel"));
    }
    if samples.frames() > SAMPLE_LIMIT as u64 {
        return Err(spectrum::limit(
            operation,
            "PCM exceeds the input frame limit",
        ));
    }
    Ok(spectrum::channel(samples, 0))
}
