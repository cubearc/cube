//! Named-port adapter for the public signal profiles.
use super::{audio, bytes, field};
use crate::{
    errors::{ErrorCode, OperationError},
    media::midi::{file as smf, pitch, time},
    media::signal::{
        cosine, fourier, goertzel, haar, mono_pcm, pcm, peaks, profiles, resample, serial_fsk,
        spectral, sstv,
    },
};
use rustfft::num_complex::Complex64;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub(super) fn supports(id: &str) -> bool {
    profiles::OPERATIONS
        .iter()
        .any(|descriptor| descriptor.id == id)
}

fn options<T: DeserializeOwned>(parameters: Value) -> Result<T, OperationError> {
    serde_json::from_value(parameters)
        .map_err(|_| OperationError::new(ErrorCode::InvalidParameter, "invalid signal parameters"))
}

fn complex<const N: usize>(inputs: &Value) -> Result<Vec<Complex64>, OperationError> {
    Ok(match field::<profiles::FourierInput<N>>(inputs, "input")? {
        profiles::FourierInput::Real { real } => real
            .into_iter()
            .map(|value| Complex64::new(value, 0.0))
            .collect(),
        profiles::FourierInput::Complex { complex } => complex
            .into_iter()
            .map(|value| Complex64::new(value.re, value.im))
            .collect(),
    })
}

fn stft(input: &Value, settings: profiles::Stft) -> Result<fourier::ShortTime, OperationError> {
    let windowing = (&settings).into();
    if let Some(samples) = input.get("pcm") {
        if settings.sample_rate.is_some() || settings.start_frame.is_some() {
            return Err(OperationError::new(
                ErrorCode::InvalidParameter,
                "PCM already supplies the sample rate and origin",
            ));
        }
        return fourier::stft_pcm(&audio::samples(samples)?, windowing);
    }
    let rate = settings.sample_rate.ok_or_else(|| {
        OperationError::new(
            ErrorCode::InvalidParameter,
            "numeric samples require an explicit sample_rate",
        )
    })?;
    let samples: Vec<f64> = field(input, "real")?;
    fourier::stft(&samples, rate, settings.start_frame.unwrap_or(0), windowing)
}

struct Mono {
    values: Vec<f64>,
    sample_rate: f64,
    start_frame: u64,
}

impl Mono {
    fn new(
        operation: &'static str,
        input: &Value,
        rate: Option<f64>,
        start: Option<u64>,
    ) -> Result<Self, OperationError> {
        if let Some(raw) = input.get("pcm") {
            if rate.is_some() || start.is_some() {
                return Err(OperationError::new(
                    ErrorCode::InvalidParameter,
                    "PCM already supplies its rate and origin",
                ));
            }
            let samples = audio::samples(raw)?;
            return Ok(Self {
                values: mono_pcm(operation, &samples)?,
                sample_rate: f64::from(samples.format().sample_rate),
                start_frame: samples.start_frame(),
            });
        }
        let sample_rate = rate.ok_or_else(|| {
            OperationError::new(
                ErrorCode::InvalidParameter,
                "numeric samples require an explicit sample_rate",
            )
        })?;
        Ok(Self {
            values: field(input, "real")?,
            sample_rate,
            start_frame: start.unwrap_or(0),
        })
    }
}

fn planar(input: &Value) -> Result<pcm::Planar, OperationError> {
    match input.get("pcm") {
        Some(samples) => Ok(pcm::Planar::from_pcm(&audio::samples(samples)?)),
        None => field(input, "planar"),
    }
}

fn conversion(result: pcm::Conversion) -> Value {
    let mut output = json!({"output":result.report});
    if let Some(bytes) = result.interleaved_pcm {
        output["pcm"] = super::images::bytes(&bytes);
    }
    output
}

fn timeline(input: &Value, p: time::Options) -> Result<time::Report, OperationError> {
    let source = &input["source"];
    let timeline = if let Some(raw) = source.get("smf") {
        time::Timeline::from_file(&smf::parse(&bytes(raw)?)?, p.track, p.tempo_policy)?
    } else {
        if p.track.is_some() || matches!(p.tempo_policy, time::TempoPolicy::Merge) {
            return Err(OperationError::new(
                ErrorCode::InvalidParameter,
                "track and merge settings require an SMF source",
            ));
        }
        let events: Vec<time::Tempo> = field(source, "tempos")?;
        time::Timeline::explicit(field(source, "division")?, &events)?
    };
    let queries: Vec<time::Query> = field(input, "queries")?;
    timeline.measurements(&queries, p.rounding, p.include_seconds)
}

fn goertzel(
    input: &Value,
    settings: profiles::Goertzel,
) -> Result<goertzel::Measurements, OperationError> {
    if let Some(samples) = input.get("pcm") {
        if settings.sample_rate.is_some() {
            return Err(OperationError::new(
                ErrorCode::InvalidParameter,
                "PCM already supplies the sample rate",
            ));
        }
        return goertzel::measure_pcm(
            &audio::samples(samples)?,
            &settings.frequencies_hz,
            settings.window,
        );
    }
    let rate = settings.sample_rate.ok_or_else(|| {
        OperationError::new(
            ErrorCode::InvalidParameter,
            "numeric samples require an explicit sample_rate",
        )
    })?;
    let samples: Vec<f64> = field(input, "real")?;
    goertzel::measure(&samples, rate, &settings.frequencies_hz, settings.window)
}

fn haar(
    input: profiles::HaarInput,
    options: profiles::Haar,
) -> Result<profiles::HaarOutput, OperationError> {
    use fourier::Direction;
    use profiles::{HaarInput, HaarOutput};
    match (input, options.direction) {
        (HaarInput::Samples { samples }, Direction::Forward) => {
            Ok(HaarOutput::Packed(haar::forward(&samples, options.levels)?))
        }
        (HaarInput::Packed { coefficients }, Direction::Inverse)
            if options
                .levels
                .is_none_or(|levels| levels == coefficients.levels) =>
        {
            Ok(HaarOutput::Samples {
                values: haar::inverse(&coefficients)?,
            })
        }
        _ => Err(OperationError::new(
            ErrorCode::InvalidInput,
            "Haar direction and levels must match the supplied samples or packed layout",
        )),
    }
}

fn rtty(input: &Value, p: profiles::Rtty) -> Result<serial_fsk::Report, OperationError> {
    let settings = serial_fsk::RttyOptions {
        mark_hz: p.mark_hz,
        polarity: p.polarity,
        decode_ita2: p.decode_ita2,
        initial_shift: p.initial_shift,
    };
    if input.get("half_symbols").is_some() {
        if p.sample_rate.is_some() || p.start_frame.is_some() || p.symbol_start != 0 {
            return Err(OperationError::new(
                ErrorCode::InvalidParameter,
                "already timed half-symbols do not have sample settings",
            ));
        }
        let symbols: Vec<Option<bool>> = field(input, "half_symbols")?;
        return serial_fsk::rtty_half_symbols(&symbols, settings);
    }
    let mono = Mono::new("audio.signal.rtty", input, p.sample_rate, p.start_frame)?;
    serial_fsk::rtty(
        &mono.values,
        mono.sample_rate,
        mono.start_frame,
        p.symbol_start,
        settings,
    )
}

pub(super) fn execute(
    id: &str,
    inputs: Value,
    parameters: Value,
    _: super::super::Budget,
    _: Option<super::super::Elapsed<'_>>,
) -> Result<Value, OperationError> {
    Ok(match id {
        "audio.signal.bell202" => {
            let p: profiles::Bell = options(parameters)?;
            let mono = Mono::new(
                "audio.signal.bell202",
                &inputs["input"],
                p.sample_rate,
                p.start_frame,
            )?;
            let result = serial_fsk::bell202(
                &mono.values,
                mono.sample_rate,
                mono.start_frame,
                p.symbol_start,
                p.framing,
            )?;
            let mut output = json!({"output":result.report});
            if let Some(raw) = result.bytes {
                output["bytes"] = super::images::bytes(&raw);
            }
            output
        }
        "audio.signal.rtty" => json!({"output":rtty(&inputs["input"],options(parameters)?)?}),
        "audio.signal.sstv" => {
            let result = sstv::decode(&bytes(&inputs["input"])?, options(parameters)?)?;
            let mut output = json!({"output":result.report});
            if let Some(image) = result.image {
                output["image"] = super::images::image(&image);
            }
            output
        }
        "midi.smf.parse" => json!({"output":smf::parse(&bytes(&inputs["input"])?)?}),
        "midi.vlq.decode" => json!({"output":smf::decode_vlq(&bytes(&inputs["input"])?)?}),
        "midi.vlq.encode" => {
            json!({"output":super::images::bytes(&smf::encode_vlq(field(&inputs,"input")?)?)})
        }
        "midi.pitch.map" => {
            json!({"output":pitch::map(field(&inputs,"input")?,options(parameters)?)?})
        }
        "midi.pitch.histogram" => {
            let notes: Vec<pitch::NoteEvent> = field(&inputs, "input")?;
            json!({"output":pitch::histogram(&notes,options(parameters)?)?})
        }
        "midi.percussion.lookup" => json!({"output":pitch::percussion(field(&inputs,"input")?)?}),
        "midi.guitar.fret" => json!({"output":pitch::fret(&field(&inputs,"input")?)?}),
        "midi.time.convert" => json!({"output":timeline(&inputs["input"],options(parameters)?)?}),
        "audio.signal.fft" => {
            json!({"output": fourier::fft(&complex::<16384>(&inputs)?, options(parameters)?)?})
        }
        "audio.signal.dft" => {
            json!({"output": fourier::dft(&complex::<256>(&inputs)?, options(parameters)?)?})
        }
        "audio.signal.stft" => json!({"output": stft(&inputs["input"], options(parameters)?)?}),
        "audio.signal.dct" => {
            let samples: profiles::Real<65536> = field(&inputs, "input")?;
            json!({"output": cosine::transform(&samples.0, options(parameters)?)?})
        }
        "audio.signal.haar" => {
            json!({"output": haar(field(&inputs, "input")?, options(parameters)?)?})
        }
        "audio.signal.goertzel" => {
            json!({"output": goertzel(&inputs["input"], options(parameters)?)?})
        }
        "audio.signal.peaks" => {
            let samples: profiles::Real<262144> = field(&inputs, "input")?;
            json!({"output": peaks::select(&samples.0, options(parameters)?)?})
        }
        "audio.signal.mid_side" => {
            let p: profiles::MidSide = options(parameters)?;
            conversion(pcm::mid_side(
                &planar(&inputs["input"])?,
                p.direction,
                p.export,
            )?)
        }
        "audio.signal.phase_invert" => {
            let p: profiles::Invert = options(parameters)?;
            conversion(pcm::invert(&planar(&inputs["input"])?, p.export)?)
        }
        "audio.signal.resample" => {
            json!({"output":resample::convert(&field(&inputs,"input")?,options(parameters)?)?})
        }
        "audio.signal.features" => {
            let p: profiles::Stft<1> = options(parameters)?;
            let mono = Mono::new(
                "audio.signal.features",
                &inputs["input"],
                p.sample_rate,
                p.start_frame,
            )?;
            json!({"output":spectral::features(&mono.values,mono.sample_rate,mono.start_frame,(&p).into())?})
        }
        "audio.signal.mel" => {
            let p: profiles::Mel = options(parameters)?;
            let mono = Mono::new(
                "audio.signal.mel",
                &inputs["input"],
                p.sample_rate,
                p.start_frame,
            )?;
            let m = spectral::Mel {
                bands: p.bands,
                minimum_hz: p.minimum_hz,
                maximum_hz: p.maximum_hz,
                coefficients: None,
            };
            json!({"output":spectral::mel(&mono.values,mono.sample_rate,mono.start_frame,(&p).into(),m)?})
        }
        "audio.signal.mfcc" => {
            let p: profiles::Mfcc = options(parameters)?;
            let mono = Mono::new(
                "audio.signal.mfcc",
                &inputs["input"],
                p.sample_rate,
                p.start_frame,
            )?;
            let m = spectral::Mel {
                bands: p.bands,
                minimum_hz: p.minimum_hz,
                maximum_hz: p.maximum_hz,
                coefficients: Some(p.coefficients),
            };
            json!({"output":spectral::mel(&mono.values,mono.sample_rate,mono.start_frame,(&p).into(),m)?})
        }
        "audio.signal.chroma" => {
            let p: profiles::Chroma = options(parameters)?;
            let mono = Mono::new(
                "audio.signal.chroma",
                &inputs["input"],
                p.sample_rate,
                p.start_frame,
            )?;
            json!({"output":spectral::chroma(&mono.values,mono.sample_rate,mono.start_frame,(&p).into(),p.reference_hz,p.normalization)?})
        }
        "audio.signal.hilbert" => {
            let samples: profiles::Real<16384> = field(&inputs, "input")?;
            let profiles::Hilbert {
                boundary: profiles::Boundary::Periodic,
                envelope,
            } = options(parameters)?;
            json!({"output": fourier::analytic(&samples.0, envelope)?})
        }
        _ => {
            return Err(OperationError::new(
                ErrorCode::InvalidParameter,
                "unknown signal profile",
            ));
        }
    })
}
