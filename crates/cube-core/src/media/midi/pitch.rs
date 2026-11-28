//! Equal temperament, General MIDI 1 percussion and explicit guitar tuning.
use super::{invalid, limit};
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

fn a440() -> f64 {
    440.0
}
fn note69() -> u8 {
    69
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    #[serde(default = "a440")]
    #[schemars(extend("exclusiveMinimum"=0.0))]
    pub reference_hz: f64,
    #[serde(default = "note69")]
    #[schemars(range(max = 127))]
    pub reference_note: u8,
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    Note {
        #[schemars(range(max = 127))]
        note: u8,
    },
    Frequency {
        #[schemars(extend("exclusiveMinimum"=0.0))]
        frequency_hz: f64,
        #[serde(default)]
        fractional_only: bool,
    },
    Interval {
        #[schemars(range(max = 127))]
        first: u8,
        #[schemars(range(max = 127))]
        second: u8,
    },
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Mapping {
    Note {
        note: u8,
        frequency_hz: f64,
        pitch_class: u8,
        octave: i16,
    },
    Frequency {
        fractional_note: f64,
        nearest_note: Option<u8>,
        cents: Option<f64>,
    },
    Interval {
        semitones: i16,
        first_pitch_class: u8,
        second_pitch_class: u8,
    },
}

fn valid_note(value: u8) -> Result<u8, OperationError> {
    if value <= 127 {
        Ok(value)
    } else {
        Err(invalid("MIDI note must be in 0..=127"))
    }
}

fn positive(value: f64) -> Result<f64, OperationError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(invalid("frequency must be finite and positive"))
    }
}

fn map_frequency(
    value: f64,
    fractional_only: bool,
    reference: Reference,
) -> Result<Mapping, OperationError> {
    let frequency = positive(value)?;
    let note = f64::from(reference.reference_note)
        + 12.0 * (frequency.log2() - reference.reference_hz.log2());
    if fractional_only {
        return Ok(Mapping::Frequency {
            fractional_note: note,
            nearest_note: None,
            cents: None,
        });
    }
    let boundary = note.clamp(0.0, 127.0);
    if (boundary - note).abs() > 1e-12 {
        return Err(invalid("frequency is outside MIDI notes 0..=127"));
    }
    // Evaluate a geometric half-semitone against the same forward formula.
    let lower = boundary.floor();
    let midpoint = reference.reference_hz
        * ((lower + 0.5 - f64::from(reference.reference_note)) / 12.0).exp2();
    let nearest = (lower + f64::from(u8::from(frequency > midpoint))) as u8;
    Ok(Mapping::Frequency {
        fractional_note: boundary,
        nearest_note: Some(nearest.min(127)),
        cents: Some(100.0 * (boundary - f64::from(nearest.min(127)))),
    })
}

/// Evaluate an explicit note, frequency or signed semitone interval.
pub fn map(query: Query, reference: Reference) -> Result<Mapping, OperationError> {
    valid_note(reference.reference_note)?;
    positive(reference.reference_hz)?;
    match query {
        Query::Note { note } => {
            valid_note(note)?;
            let frequency = reference.reference_hz
                * (f64::from(i16::from(note) - i16::from(reference.reference_note)) / 12.0).exp2();
            Ok(Mapping::Note {
                note,
                frequency_hz: positive(frequency)?,
                pitch_class: note % 12,
                octave: i16::from(note / 12) - 1,
            })
        }
        Query::Frequency {
            frequency_hz,
            fractional_only,
        } => map_frequency(frequency_hz, fractional_only, reference),
        Query::Interval { first, second } => {
            valid_note(first)?;
            valid_note(second)?;
            Ok(Mapping::Interval {
                semitones: i16::from(second) - i16::from(first),
                first_pitch_class: first % 12,
                second_pitch_class: second % 12,
            })
        }
    }
}

const DRUMS: [&str; 47] = [
    "Acoustic Bass Drum",
    "Bass Drum 1",
    "Side Stick",
    "Acoustic Snare",
    "Hand Clap",
    "Electric Snare",
    "Low Floor Tom",
    "Closed Hi-Hat",
    "High Floor Tom",
    "Pedal Hi-Hat",
    "Low Tom",
    "Open Hi-Hat",
    "Low-Mid Tom",
    "Hi-Mid Tom",
    "Crash Cymbal 1",
    "High Tom",
    "Ride Cymbal 1",
    "Chinese Cymbal",
    "Ride Bell",
    "Tambourine",
    "Splash Cymbal",
    "Cowbell",
    "Crash Cymbal 2",
    "Vibraslap",
    "Ride Cymbal 2",
    "Hi Bongo",
    "Low Bongo",
    "Mute Hi Conga",
    "Open Hi Conga",
    "Low Conga",
    "High Timbale",
    "Low Timbale",
    "High Agogo",
    "Low Agogo",
    "Cabasa",
    "Maracas",
    "Short Whistle",
    "Long Whistle",
    "Short Guiro",
    "Long Guiro",
    "Claves",
    "Hi Wood Block",
    "Low Wood Block",
    "Mute Cuica",
    "Open Cuica",
    "Mute Triangle",
    "Open Triangle",
];

fn channel(value: u8) -> Result<u8, OperationError> {
    if (1..=16).contains(&value) {
        Ok(value)
    } else {
        Err(invalid("MIDI channel must be numbered 1..=16"))
    }
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Drum {
    #[schemars(range(min = 1, max = 16))]
    pub channel: u8,
    #[schemars(range(max = 127))]
    pub note: u8,
}

#[derive(Serialize, JsonSchema)]
pub struct Instrument {
    pub channel: u8,
    pub note: u8,
    pub instrument: Option<&'static str>,
}

/// Look up a channel-10 General MIDI Level 1 percussion key.
pub fn percussion(input: Drum) -> Result<Instrument, OperationError> {
    channel(input.channel)?;
    valid_note(input.note)?;
    let instrument = (input.channel == 10)
        .then(|| {
            input
                .note
                .checked_sub(35)
                .and_then(|index| DRUMS.get(usize::from(index)).copied())
        })
        .flatten();
    Ok(Instrument {
        channel: input.channel,
        note: input.note,
        instrument,
    })
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fret {
    #[schemars(range(min = 1, max = 128))]
    pub string: usize,
    #[schemars(range(max = 36))]
    pub fret: u8,
    #[schemars(length(min = 1, max = 128))]
    pub tuning: Vec<u8>,
}

#[derive(Serialize, JsonSchema)]
pub struct Fretted {
    pub string: usize,
    pub fret: u8,
    pub open_note: u8,
    pub note: u8,
}

/// Add a fret to the selected one-based index of the caller's tuning.
pub fn fret(input: &Fret) -> Result<Fretted, OperationError> {
    if input.tuning.len() > 128 {
        return Err(limit("tuning exceeds 128 strings"));
    }
    if input.fret > 36 || input.tuning.iter().any(|note| *note > 127) {
        return Err(invalid("invalid MIDI tuning or fret"));
    }
    let open_note = input
        .string
        .checked_sub(1)
        .and_then(|string| input.tuning.get(string))
        .copied()
        .ok_or_else(|| invalid("string is outside the supplied tuning"))?;
    Ok(Fretted {
        string: input.string,
        fret: input.fret,
        open_note,
        note: valid_note(open_note + input.fret)?,
    })
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteEvent {
    #[schemars(range(max = 127))]
    pub note: u8,
    #[schemars(range(min = 1, max = 16))]
    pub channel: u8,
    pub duration_ticks: Option<u64>,
}

#[derive(Clone, Copy, Default, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    #[default]
    Count,
    Duration,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HistogramOptions {
    #[serde(default)]
    pub weight: Weight,
    #[serde(default)]
    pub include_percussion: bool,
}

#[derive(Serialize, JsonSchema)]
pub struct Histogram {
    pub pitch_classes: [crate::numbers::analysis::Unsigned; 12],
    pub weight: Weight,
    pub included_events: usize,
}

/// Count pitch classes or sum exact tick durations under an explicit percussion rule.
pub fn histogram(
    events: &[NoteEvent],
    options: HistogramOptions,
) -> Result<Histogram, OperationError> {
    if events.len() > 65_536 {
        return Err(limit("histogram exceeds 65536 note events"));
    }
    let mut classes = [0_u128; 12];
    let mut included_events = 0;
    for event in events {
        let note = valid_note(event.note)?;
        let channel = channel(event.channel)?;
        let weight = match options.weight {
            Weight::Count => 1,
            Weight::Duration => event
                .duration_ticks
                .ok_or_else(|| invalid("duration weighting requires explicit tick lengths"))?,
        };
        if channel != 10 || options.include_percussion {
            classes[usize::from(note % 12)] += u128::from(weight);
            included_events += 1;
        }
    }
    Ok(Histogram {
        pitch_classes: classes.map(crate::numbers::analysis::Unsigned),
        weight: options.weight,
        included_events,
    })
}
