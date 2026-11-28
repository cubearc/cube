//! Exact piecewise MIDI tempo maps and SMPTE tick conversion.
use super::{
    file::{Division, File, Message, Track},
    invalid, limit,
};
use crate::{errors::OperationError, numbers::analysis::Unsigned};
use num_integer::Integer;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DEFAULT_TEMPO: u32 = 500_000;
const MAX_CHANGES: usize = 4_096;
const MAX_QUERIES: usize = 65_536;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Microseconds {
    pub numerator: Unsigned,
    pub denominator: Unsigned,
}

impl Microseconds {
    pub fn reduced(numerator: u128, denominator: u128) -> Result<Self, OperationError> {
        if denominator == 0 {
            return Err(invalid("time requires a positive denominator"));
        }
        let gcd = numerator.gcd(&denominator);
        Ok(Self {
            numerator: Unsigned(numerator / gcd),
            denominator: Unsigned(denominator / gcd),
        })
    }
    fn seconds(self) -> f64 {
        (self.numerator.0 as f64 / self.denominator.0 as f64) / 1_000_000.0
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tempo {
    pub tick: u64,
    #[schemars(range(min = 1, max = 16777215))]
    pub microseconds_per_quarter: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Rounding {
    #[default]
    Floor,
    Ceil,
    NearestTiesEven,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TempoPolicy {
    #[default]
    TrackZero,
    Merge,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub track: Option<u16>,
    #[serde(default)]
    pub tempo_policy: TempoPolicy,
    #[serde(default)]
    pub rounding: Rounding,
    #[serde(default)]
    pub include_seconds: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    Tick { tick: u64 },
    Time { microseconds: Microseconds },
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Answer {
    Tick {
        tick: u64,
        microseconds: Microseconds,
        seconds: Option<f64>,
    },
    Time {
        tick: u64,
    },
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub division: Division,
    pub track: Option<u16>,
    pub answers: Vec<Answer>,
}

struct Segment {
    tick: u64,
    scaled_micros: u128,
    tempo: u32,
}

impl Segment {
    fn prefix(&self, tick: u64) -> u128 {
        self.scaled_micros + u128::from(tick - self.tick) * u128::from(self.tempo)
    }
}

enum Basis {
    Musical { ppqn: u16, segments: Vec<Segment> },
    Fixed(Microseconds),
}

pub struct Timeline {
    division: Division,
    track: Option<u16>,
    basis: Basis,
}

fn segment_map(events: &[Tempo]) -> Vec<Segment> {
    let mut segments = vec![Segment {
        tick: 0,
        scaled_micros: 0,
        tempo: DEFAULT_TEMPO,
    }];
    for change in events {
        let last = segments.last_mut().expect("default tempo");
        if change.tick == last.tick {
            last.tempo = change.microseconds_per_quarter;
        } else {
            let scaled_micros = last.prefix(change.tick);
            segments.push(Segment {
                tick: change.tick,
                scaled_micros,
                tempo: change.microseconds_per_quarter,
            });
        }
    }
    segments
}

fn overflow() -> OperationError {
    invalid("exact MIDI time arithmetic overflowed")
}

fn rounded(base: u64, n: u128, d: u128, rounding: Rounding) -> Result<u64, OperationError> {
    let remainder = n % d;
    let mut result = u64::try_from(n / d)
        .ok()
        .and_then(|ticks| base.checked_add(ticks))
        .ok_or_else(overflow)?;
    let increment = match rounding {
        Rounding::Floor => false,
        Rounding::Ceil => remainder != 0,
        Rounding::NearestTiesEven => {
            remainder > d - remainder || (remainder == d - remainder && result % 2 != 0)
        }
    };
    if increment {
        result = result.checked_add(1).ok_or_else(overflow)?;
    }
    Ok(result)
}

fn tempos(track: &Track) -> impl Iterator<Item = Result<Tempo, OperationError>> + '_ {
    track
        .events
        .iter()
        .filter_map(|event| match &event.message {
            Message::Meta {
                meta_type: 0x51,
                payload,
            } => Some((|| {
                let [a, b, c] = payload
                    .data
                    .as_slice()
                    .try_into()
                    .map_err(|_| invalid("invalid MIDI Set Tempo payload"))?;
                Ok(Tempo {
                    tick: event.tick,
                    microseconds_per_quarter: u32::from_be_bytes([0, a, b, c]),
                })
            })()),
            _ => None,
        })
}

fn collect_tempos(tracks: &[Track]) -> Result<Vec<Tempo>, OperationError> {
    tracks
        .iter()
        .flat_map(tempos)
        .take(MAX_CHANGES + 1)
        .collect()
}

fn check_other_tracks(base: &[Tempo], others: &[Track]) -> Result<(), OperationError> {
    let mut count = base.len();
    for item in others.iter().flat_map(tempos) {
        let event = item?;
        count += 1;
        if count > MAX_CHANGES {
            return Err(limit("tempo map exceeds 4096 changes"));
        }
        let last = base.partition_point(|entry| entry.tick <= event.tick);
        if last == 0
            || base[last - 1].tick != event.tick
            || base[last - 1].microseconds_per_quarter != event.microseconds_per_quarter
        {
            return Err(invalid(
                "format-1 tempo disagrees with track zero; choose merge explicitly",
            ));
        }
    }
    Ok(())
}

impl Timeline {
    /// Build a timeline from a positive division and sorted explicit tempo events.
    pub fn explicit(division: Division, events: &[Tempo]) -> Result<Self, OperationError> {
        if events.len() > MAX_CHANGES {
            return Err(limit("tempo map exceeds 4096 changes"));
        }
        if events.windows(2).any(|items| items[0].tick > items[1].tick)
            || events
                .iter()
                .any(|item| !(1..=0xff_ffff).contains(&item.microseconds_per_quarter))
        {
            return Err(invalid(
                "tempo events must be sorted with positive 24-bit tempo values",
            ));
        }
        let basis = match division.validate()? {
            Division::Ppqn { ticks_per_quarter } => Basis::Musical {
                ppqn: ticks_per_quarter,
                segments: segment_map(events),
            },
            Division::Smpte {
                frames_per_second,
                ticks_per_frame,
            } => {
                let (fps, den) = if frames_per_second == 29 {
                    (30_000, 1001)
                } else {
                    (u128::from(frames_per_second), 1)
                };
                Basis::Fixed(Microseconds::reduced(
                    1_000_000 * den,
                    fps * u128::from(ticks_per_frame),
                )?)
            }
        };
        Ok(Self {
            division,
            track: None,
            basis,
        })
    }

    /// Build a timeline from an SMF. Format 2 requires an explicit track.
    pub fn from_file(
        file: &File,
        track: Option<u16>,
        policy: TempoPolicy,
    ) -> Result<Self, OperationError> {
        let (events, selected) = match file.header.format {
            0 | 1 if track.is_none_or(|index| index == 0) && !file.tracks.is_empty() => {
                let events = if matches!(file.header.division, Division::Smpte { .. }) {
                    Vec::new()
                } else if matches!(policy, TempoPolicy::Merge) {
                    let mut events = collect_tempos(&file.tracks)?;
                    if events.len() > MAX_CHANGES {
                        return Err(limit("tempo map exceeds 4096 changes"));
                    }
                    events.sort_by_key(|tempo| tempo.tick);
                    events
                } else {
                    let first = collect_tempos(&file.tracks[..1])?;
                    check_other_tracks(&first, &file.tracks[1..])?;
                    first
                };
                (events, Some(0))
            }
            2 => {
                let index = track
                    .ok_or_else(|| invalid("format 2 requires an explicit independent track"))?;
                let selected = file
                    .tracks
                    .get(usize::from(index))
                    .ok_or_else(|| invalid("MIDI track is absent"))?;
                let events = if matches!(file.header.division, Division::Smpte { .. }) {
                    Vec::new()
                } else {
                    tempos(selected)
                        .take(MAX_CHANGES + 1)
                        .collect::<Result<_, _>>()?
                };
                (events, Some(index))
            }
            _ => return Err(invalid("track selection does not match the SMF format")),
        };
        let mut timeline = Self::explicit(file.header.division, &events)?;
        timeline.track = selected;
        Ok(timeline)
    }

    /// Convert a tick to an exact reduced rational count of microseconds.
    pub fn at_tick(&self, tick: u64) -> Result<Microseconds, OperationError> {
        match &self.basis {
            Basis::Fixed(unit) => {
                Microseconds::reduced(u128::from(tick) * unit.numerator.0, unit.denominator.0)
            }
            Basis::Musical { ppqn, segments } => {
                let position = segments.partition_point(|segment| segment.tick <= tick) - 1;
                Microseconds::reduced(segments[position].prefix(tick), u128::from(*ppqn))
            }
        }
    }

    /// Invert an exact time with caller-selected integer rounding.
    pub fn at_time(&self, time: Microseconds, rounding: Rounding) -> Result<u64, OperationError> {
        let time = Microseconds::reduced(time.numerator.0, time.denominator.0)?;
        let (n, d) = (time.numerator.0, time.denominator.0);
        match &self.basis {
            Basis::Fixed(unit) => rounded(
                0,
                n.checked_mul(unit.denominator.0).ok_or_else(overflow)?,
                d.checked_mul(unit.numerator.0).ok_or_else(overflow)?,
                rounding,
            ),
            Basis::Musical { ppqn, segments } => {
                let scaled = n.checked_mul(u128::from(*ppqn)).ok_or_else(overflow)?;
                let position =
                    segments.partition_point(|segment| segment.scaled_micros <= scaled / d) - 1;
                let segment = &segments[position];
                let offset = scaled - segment.scaled_micros * d;
                rounded(
                    segment.tick,
                    offset,
                    d.checked_mul(u128::from(segment.tempo))
                        .ok_or_else(overflow)?,
                    rounding,
                )
            }
        }
    }

    /// Evaluate a bounded list of tick and time queries in input order.
    pub fn measurements(
        &self,
        queries: &[Query],
        rounding: Rounding,
        seconds: bool,
    ) -> Result<Report, OperationError> {
        if queries.len() > MAX_QUERIES {
            return Err(limit("timeline exceeds 65536 queries"));
        }
        let answers = queries
            .iter()
            .map(|query| match query {
                Query::Tick { tick } => {
                    let microseconds = self.at_tick(*tick)?;
                    Ok(Answer::Tick {
                        tick: *tick,
                        microseconds,
                        seconds: seconds.then(|| microseconds.seconds()),
                    })
                }
                Query::Time { microseconds } => Ok(Answer::Time {
                    tick: self.at_time(*microseconds, rounding)?,
                }),
            })
            .collect::<Result<_, OperationError>>()?;
        Ok(Report {
            division: self.division,
            track: self.track,
            answers,
        })
    }
}
