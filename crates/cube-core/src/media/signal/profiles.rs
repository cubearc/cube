//! Versioned direct-operation contracts for signal profiles.
use super::{
    MIB, cosine, fourier, goertzel, haar, pcm, peaks, resample, serial_fsk, spectral, sstv,
};
use crate::{
    encoding::ita2,
    errors::OperationError,
    media::{
        midi::{file as smf, pitch, time},
        spectrogram::FinalWindow,
        spectrum::Window,
    },
    operations::{
        Descriptor,
        contracts::{self as c, values},
    },
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

pub const MAX_DOCUMENT: usize = 32 * MIB;

#[derive(Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum FourierInput<const N: usize> {
    Real {
        #[schemars(length(max = N))]
        real: Vec<f64>,
    },
    Complex {
        #[schemars(length(max = N))]
        complex: Vec<fourier::ComplexSample>,
    },
}

#[derive(JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum SignalInput {
    Real {
        #[schemars(length(max = 262_144))]
        real: Vec<f64>,
    },
    Pcm {
        pcm: values::Pcm,
    },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stft<const MIN: usize = 8> {
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub sample_rate: Option<f64>,
    pub start_frame: Option<u64>,
    #[schemars(range(min = MIN, max = 16384))]
    pub fft_size: usize,
    #[schemars(range(min = 1, max = 16384))]
    pub hop_size: usize,
    #[serde(default)]
    pub window: Window,
    #[serde(default)]
    pub final_window: FinalWindow,
}

impl<const MIN: usize> From<&Stft<MIN>> for fourier::Windowing {
    fn from(value: &Stft<MIN>) -> Self {
        Self {
            fft_size: value.fft_size,
            hop_size: value.hop_size,
            window: value.window,
            final_window: value.final_window,
        }
    }
}

#[derive(Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Boundary {
    #[default]
    Periodic,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hilbert {
    #[serde(default)]
    pub boundary: Boundary,
    #[serde(default)]
    pub envelope: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum HaarInput {
    Samples {
        #[schemars(length(max = 262_144))]
        samples: Vec<f64>,
    },
    Packed {
        coefficients: haar::Coefficients,
    },
}

#[derive(JsonSchema, serde::Serialize)]
#[serde(untagged)]
pub enum HaarOutput {
    Packed(haar::Coefficients),
    Samples { values: Vec<f64> },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Haar {
    pub direction: fourier::Direction,
    #[schemars(range(min = 1, max = 18))]
    pub levels: Option<u32>,
}

fn rectangular() -> Window {
    Window::Rectangular
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Goertzel {
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    pub sample_rate: Option<f64>,
    #[schemars(length(max = 256))]
    pub frequencies_hz: Vec<f64>,
    #[serde(default = "rectangular")]
    pub window: Window,
}

#[derive(JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum AudioInput {
    Planar { planar: pcm::Planar },
    Pcm { pcm: values::Pcm },
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MidSide {
    pub direction: fourier::Direction,
    pub export: Option<pcm::Export>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Invert {
    pub export: Option<pcm::Export>,
}

fn twenty() -> usize {
    20
}
fn thirteen() -> usize {
    13
}
fn a440() -> f64 {
    440.0
}

macro_rules! spectral_args {
    ($name:ident { $( $(#[$attr:meta])* $field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Deserialize, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name {
            #[schemars(extend("exclusiveMinimum" = 0.0))]
            pub sample_rate: Option<f64>,
            pub start_frame: Option<u64>,
            #[schemars(range(min = 8, max = 16384))]
            pub fft_size: usize,
            #[schemars(range(min = 1, max = 16384))]
            pub hop_size: usize,
            #[serde(default)]
            pub final_window: FinalWindow,
            $( $(#[$attr])* pub $field: $ty, )*
        }
        impl From<&$name> for fourier::Windowing {
            fn from(args: &$name) -> Self {
                Self { fft_size:args.fft_size,hop_size:args.hop_size,window:Window::Hann,final_window:args.final_window }
            }
        }
    };
}

spectral_args!(Mel {
    #[serde(default = "twenty")] #[schemars(range(min = 20, max = 128))] bands: usize,
    #[serde(default)] minimum_hz: f64,
    maximum_hz: Option<f64>,
});

spectral_args!(Mfcc {
    #[serde(default = "twenty")] #[schemars(range(min = 20, max = 128))] bands: usize,
    #[serde(default)] minimum_hz: f64,
    maximum_hz: Option<f64>,
    #[serde(default = "thirteen")] #[schemars(range(min = 1, max = 128))] coefficients: usize,
});

spectral_args!(Chroma {
    #[serde(default = "a440")]
    #[schemars(extend("exclusiveMinimum" = 0.0))]
    reference_hz: f64,
    #[serde(default)]
    normalization: spectral::Normalize,
});

#[derive(Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Real<const N: usize>(#[schemars(length(max = N))] pub Vec<f64>);

#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(JsonSchema)]
#[serde(transparent)]
pub struct Vlq(#[schemars(range(max = 268435455))] pub u32);

#[derive(JsonSchema)]
#[serde(transparent)]
pub struct NoteEvents(#[schemars(length(max = 65536))] pub Vec<pitch::NoteEvent>);

#[derive(JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum TempoSource {
    Explicit {
        division: smf::Division,
        #[schemars(length(max = 4096))]
        tempos: Vec<time::Tempo>,
    },
    Smf {
        smf: values::Bytes,
    },
}

#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TempoRequest {
    pub source: TempoSource,
    #[schemars(length(max = 65536))]
    pub queries: Vec<time::Query>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Bell {
    pub sample_rate: Option<f64>,
    pub start_frame: Option<u64>,
    #[serde(default)]
    pub symbol_start: usize,
    #[serde(default)]
    pub framing: serial_fsk::BellFraming,
}

#[derive(JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum RttyInput {
    Signal(SignalInput),
    HalfSymbols {
        #[schemars(length(max = 65536))]
        half_symbols: Vec<Option<bool>>,
    },
}

fn default_mark() -> f64 {
    2125.0
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rtty {
    pub sample_rate: Option<f64>,
    pub start_frame: Option<u64>,
    #[serde(default)]
    pub symbol_start: usize,
    #[serde(default = "default_mark")]
    pub mark_hz: f64,
    pub polarity: serial_fsk::Polarity,
    #[serde(default)]
    pub decode_ita2: bool,
    #[serde(default)]
    pub initial_shift: ita2::Shift,
}

const fn port<T: JsonSchema>(name: &'static str) -> c::Port {
    c::Port {
        name,
        semantic_type: "json",
        schema: c::schema::<T>,
        required: true,
    }
}

const fn bytes(name: &'static str) -> c::Port {
    c::Port {
        name,
        semantic_type: "bytes",
        schema: c::schema::<values::Bytes>,
        required: true,
    }
}

const PCM_OUTPUTS: &[c::Port] = &[
    port::<pcm::Report>("output"),
    c::Port {
        name: "pcm",
        semantic_type: "bytes",
        schema: c::schema::<values::Bytes>,
        required: false,
    },
];

fn fixture(id: &'static str) -> Result<c::Fixture, OperationError> {
    let fixtures: Value =
        serde_json::from_str(include_str!("fixtures.json")).expect("reviewed signal fixtures");
    let row = &fixtures[id];
    assert!(row.is_object(), "missing signal fixture for {id}");
    Ok(c::Fixture {
        inputs: row["inputs"].clone(),
        parameters: row["parameters"].clone(),
        outputs: row["outputs"].clone(),
    })
}

macro_rules! row {
    ($id:literal, $slug:literal, $description:literal, $params:ty, $input:ty => $output:ty,
     $bytes_in:expr, $bytes_out:expr, $items:expr, $work:expr, $scratch:expr) => {
        row!($id,@ports $slug,$description,$params, &[port::<$input>("input")] => &[port::<$output>("output")],$bytes_in,$bytes_out,$items,$work,$scratch)
    };
    ($id:literal, @ports $slug:literal, $description:literal, $params:ty, $inputs:expr => $outputs:expr,
     $bytes_in:expr, $bytes_out:expr, $items:expr, $work:expr, $scratch:expr) => {
        c::Entry {
            operation_version: 1,
            descriptor: Descriptor {
                id: $id,
                category: "audio",
                description: $description,
                input_type: "json",
                output_type: "json",
                parameters: &[],
                deterministic: true,
                reversible: None,
                command: concat!("audio profile ", $slug),
                example: concat!("cube audio profile ", $slug, " --input request.json"),
            },
            inputs: $inputs,
            outputs: $outputs,
            parameters: c::schema::<$params>,
            limits: c::Limits {
                max_input_bytes: Some($bytes_in),
                max_output_bytes: Some($bytes_out),
                max_items: Some($items),
                max_work: Some($work),
                max_memory_bytes: Some($scratch),
            },
            fixture: || fixture($id),
        }
    };
}

pub(crate) const ROWS: &[c::Entry] = &[
    row!("audio.signal.fft", "fft", "Compute bounded complex FFT and inverse FFT with explicit normalization and an optional frequency axis.", fourier::Options, FourierInput<16384> => fourier::Transform, 2 << 20, 16 << 20, 16384, 8 << 20, 32 << 20),
    row!("audio.signal.dft", "dft", "Compute the explicit complex direct Fourier sum on at most 256 values.", fourier::Options, FourierInput<256> => fourier::Transform, 1 << 20, 16 << 20, 256, 65536, 32 << 20),
    row!("audio.signal.stft", "stft", "Compute complex short-time Fourier coefficients with explicit periodic window and tail handling.", Stft, SignalInput => fourier::ShortTime, 16 << 20, 16 << 20, 65536, 8 << 20, 32 << 20),
    row!("audio.signal.hilbert", "hilbert", "Compute the analytic signal and optional envelope using a periodic finite-record Hilbert FFT mask.", Hilbert, Real<16384> => fourier::Analytic, 1 << 20, 16 << 20, 65536, 8 << 20, 32 << 20),
    row!("audio.signal.dct", "dct", "Compute an orthonormal DCT-II or DCT-III over a real vector or rectangular matrix.", cosine::Options, Real<65536> => cosine::Transform, 2 << 20, 16 << 20, 65536, 8 << 20, 32 << 20),
    row!("audio.signal.haar", "haar", "Transform an explicit power-of-two signal into packed orthonormal Haar bands or reconstruct it.", Haar, HaarInput => HaarOutput, 8 << 20, 16 << 20, 262144, 4 << 20, 16 << 20),
    row!("audio.signal.goertzel", "goertzel", "Measure ordered caller-selected frequencies using a phase-corrected generalized Goertzel recurrence.", Goertzel, SignalInput => goertzel::Measurements, 16 << 20, 1 << 20, 262144, 16 << 20, 16 << 20),
    row!("audio.signal.peaks", "peaks", "Select bounded local peaks with stable plateau, prominence and distance rules.", peaks::Options, Real<262144> => Vec<peaks::Peak>, 8 << 20, 8 << 20, 65536, 16 << 20, 16 << 20),
    row!("audio.signal.mid_side", @ports "mid-side", "Convert ordered stereo channels to and from normalized mid-side, with optional explicit PCM export.", MidSide, &[port::<AudioInput>("input")] => PCM_OUTPUTS, 32 << 20, 32 << 20, 1 << 20, 16 << 20, 48 << 20),
    row!("audio.signal.phase_invert", @ports "phase-invert", "Invert normalized selected channels and optionally export explicitly quantized PCM.", Invert, &[port::<AudioInput>("input")] => PCM_OUTPUTS, 32 << 20, 32 << 20, 1 << 20, 16 << 20, 48 << 20),
    row!("audio.signal.resample", "resample", "Resample planar audio with a fixed bandlimited Blackman sinc and an exact rational frame count.", resample::Options, pcm::Planar => resample::Report, 32 << 20, 32 << 20, 1 << 20, 32 << 20, 96 << 20),
    row!("audio.signal.features", "features", "Measure framed RMS, zero crossings, spectral centroid and positive normalized spectral flux.", Stft<1>, SignalInput => spectral::Features, 16 << 20, 8 << 20, 65536, 8 << 20, 32 << 20),
    row!("audio.signal.mel", "mel", "Measure linear power in bounded HTK Mel bands over a periodic Hann STFT.", Mel, SignalInput => spectral::Matrix, 16 << 20, 16 << 20, 65536, 16 << 20, 48 << 20),
    row!("audio.signal.mfcc", "mfcc", "Return orthonormal cepstral coefficients of floored natural log HTK Mel power.", Mfcc, SignalInput => spectral::Matrix, 16 << 20, 16 << 20, 65536, 16 << 20, 48 << 20),
    row!("audio.signal.chroma", "chroma", "Sum one-sided STFT power into twelve equal-temperament pitch classes and optionally normalize each frame.", Chroma, SignalInput => spectral::Matrix, 16 << 20, 16 << 20, 65536, 16 << 20, 48 << 20),
    row!("midi.smf.parse", @ports "midi-parse", "Validate a bounded Standard MIDI File and retain exact ordered event payloads, offsets and ticks.", Empty, &[bytes("input")] => &[port::<smf::File>("output")], 24 << 20, 16 << 20, 65536, 32 << 20, 64 << 20),
    row!("midi.vlq.decode", @ports "midi-vlq-decode", "Decode one shortest-form Standard MIDI File variable-length quantity.", Empty, &[bytes("input")] => &[port::<smf::Vlq>("output")], 1 << 10, 1 << 10, 4, 4, 1 << 10),
    row!("midi.vlq.encode", @ports "midi-vlq-encode", "Encode an exact unsigned 28-bit integer using shortest-form MIDI VLQ bytes.", Empty, &[port::<Vlq>("input")] => &[bytes("output")], 1 << 10, 1 << 10, 4, 4, 1 << 10),
    row!("midi.pitch.map", "midi-pitch", "Map a note, frequency or signed interval in explicit twelve-tone equal temperament.", pitch::Reference, pitch::Query => pitch::Mapping, 1 << 10, 1 << 10, 1, 1 << 10, 1 << 10),
    row!("midi.pitch.histogram", "midi-histogram", "Count exact MIDI pitch classes or sum explicitly supplied note durations.", pitch::HistogramOptions, NoteEvents => pitch::Histogram, 8 << 20, 8 << 20, 65536, 1 << 20, 8 << 20),
    row!("midi.percussion.lookup", "midi-percussion", "Look up a General MIDI Level 1 channel-10 percussion key.", Empty, pitch::Drum => pitch::Instrument, 1 << 10, 1 << 10, 1, 1 << 10, 1 << 10),
    row!("midi.guitar.fret", "midi-fret", "Compute one fret's MIDI note from a caller-supplied ordered open-string tuning.", Empty, pitch::Fret => pitch::Fretted, 4 << 10, 1 << 10, 128, 1 << 10, 4 << 10),
    row!("midi.time.convert", "midi-time", "Convert ordered MIDI ticks and exact rational microseconds with explicit tempo and rounding rules.", time::Options, TempoRequest => time::Report, 32 << 20, 8 << 20, 65536, 4 << 20, 16 << 20),
    row!("audio.signal.bell202", @ports "bell202", "Measure and frame caller-aligned Bell 202 1200 baud tones with optional 8N1 bytes.", Bell,
        &[port::<SignalInput>("input")] => &[port::<serial_fsk::Report>("output"), c::Port {required:false, ..bytes("bytes")}], 16 << 20, 8 << 20, 65536, 16 << 20, 32 << 20),
    row!("audio.signal.rtty", "rtty", "Frame explicit 500/11 baud RTTY and optionally decode complete units in ITU-T S.1 ITA2.", Rtty, RttyInput => serial_fsk::Report, 16 << 20, 8 << 20, 65536, 16 << 20, 32 << 20),
    row!("audio.signal.sstv", @ports "sstv", "Decode aligned Robot36, Martin M1 or Scottie S1 frames and line slices from PCM16LE with sync evidence.", sstv::Options,
        &[bytes("input")] => &[port::<sstv::Report>("output"),c::Port {name:"image",semantic_type:"image.samples",schema:c::schema::<values::Image>,required:false}], 24 << 20, 4 << 20, 6 << 20, 64 << 20, 64 << 20),
];

const fn descriptors<const N: usize>() -> [Descriptor; N] {
    let mut values = [ROWS[0].descriptor; N];
    let mut index = 0;
    while index < N {
        values[index] = ROWS[index].descriptor;
        index += 1;
    }
    values
}

pub const OPERATIONS: &[Descriptor] = &descriptors::<{ ROWS.len() }>();

pub(crate) fn bound_budget(
    operation: &str,
    mut budget: crate::operations::execution::Budget,
) -> crate::operations::execution::Budget {
    if let Some(profile) = ROWS.iter().find(|entry| entry.descriptor.id == operation) {
        if let Some(maximum) = profile.limits.max_input_bytes {
            budget.input_bytes = budget.input_bytes.min(maximum as usize);
        }
        if let Some(maximum) = profile.limits.max_output_bytes {
            budget.output_bytes = budget.output_bytes.min(maximum as usize);
        }
    }
    budget
}

/// Resolve the CLI profile slug from the same catalog used by the SDK adapters.
pub fn command(slug: &str) -> Option<&'static str> {
    OPERATIONS
        .iter()
        .find(|row| row.command.strip_prefix("audio profile ") == Some(slug))
        .map(|row| row.id)
}
