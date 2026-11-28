//! Caller-aligned Robot36, Martin M1 and Scottie S1 decoder over mono PCM16LE.
use super::{MIB, goertzel, invalid};
use crate::{
    errors::OperationError,
    image::{ColorModel, Image},
    media::spectrum,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{f64::consts::TAU, ops::Range};

const OP: &str = "audio.signal.sstv";
const WIDTH: usize = 320;
const VIS_TIME: u64 = 910_000;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Robot36,
    MartinM1,
    ScottieS1,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Header {
    #[default]
    Vis,
    Omitted,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Slice {
    #[schemars(range(max = 255))]
    pub first_line: u16,
    #[schemars(range(min = 1, max = 256))]
    pub line_count: u16,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub mode: Mode,
    #[schemars(range(min = 8000, max = 48000))]
    pub sample_rate: u32,
    #[serde(default)]
    pub header: Header,
    #[serde(default)]
    pub start_sample: usize,
    pub slice: Option<Slice>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Decoded,
    Incomplete,
    VisMismatch,
    Uncertain,
}

#[derive(Serialize, JsonSchema)]
pub struct Line {
    pub index: u16,
    pub start_sample: usize,
    pub sync: bool,
    pub uncertain_components: u16,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub mode: Mode,
    pub status: Status,
    pub sample_rate: u32,
    pub first_line: u16,
    pub requested_lines: u16,
    pub start_sample: usize,
    pub end_sample: usize,
    pub vis: Option<u8>,
    pub lines: Vec<Line>,
}

pub struct Decoded {
    pub image: Option<Image>,
    pub report: Report,
}

struct Timing {
    lines: u16,
    vis: u8,
    period: u64,
    sync: u64,
    sync_duration: u64,
}

impl Mode {
    fn timing(self) -> Timing {
        match self {
            Mode::Robot36 => Timing {
                lines: 240,
                vis: 8,
                period: 150_000,
                sync: 0,
                sync_duration: 9_000,
            },
            Mode::MartinM1 => Timing {
                lines: 256,
                vis: 44,
                period: 446_446,
                sync: 0,
                sync_duration: 4_862,
            },
            Mode::ScottieS1 => Timing {
                lines: 256,
                vis: 60,
                period: 428_220,
                sync: 279_480,
                sync_duration: 9_000,
            },
        }
    }
}

struct Pcm<'a> {
    data: &'a [u8],
    rate: u32,
    start: usize,
}

impl Pcm<'_> {
    fn index(&self, time: u64) -> usize {
        self.start + (u64::from(self.rate) * time / 1_000_000) as usize
    }
    fn sample(&self, index: usize) -> f64 {
        f64::from(i16::from_le_bytes([
            self.data[2 * index],
            self.data[2 * index + 1],
        ])) / 32768.0
    }

    fn tone(&self, start: u64, duration: u64, frequency: f64) -> bool {
        let values: Vec<_> = (self.index(start)..self.index(start + duration))
            .map(|index| self.sample(index))
            .collect();
        let energy = values.iter().map(|sample| sample * sample).sum::<f64>();
        let matched = goertzel::dtft(&values, TAU * frequency / f64::from(self.rate)).norm_sqr();
        energy > 1e-6 * values.len() as f64 && matched >= 0.24 * energy * values.len() as f64
    }

    fn vis(&self) -> Option<u8> {
        if ![
            (0, 300_000, 1900.0),
            (300_000, 10_000, 1200.0),
            (310_000, 300_000, 1900.0),
            (610_000, 30_000, 1200.0),
            (880_000, 30_000, 1200.0),
        ]
        .into_iter()
        .all(|(start, length, f)| self.tone(start, length, f))
        {
            return None;
        }
        let mut data = 0_u8;
        for bit in 0..8 {
            let start = 640_000 + 30_000 * bit;
            match (
                self.tone(start, 30_000, 1100.0),
                self.tone(start, 30_000, 1300.0),
            ) {
                (true, false) => data |= 1 << bit,
                (false, true) => {}
                _ => return None,
            }
        }
        data.count_ones().is_multiple_of(2).then_some(data & 0x7f)
    }

    fn intensity(&self, interval: Range<usize>) -> Option<f64> {
        // The second-order recurrence is exact for a stationary sinusoid.
        // A local least-squares estimate avoids division by one zero crossing.
        let (mut correlation, mut power) = (0.0, 0.0);
        for i in interval {
            let twice = 2.0 * self.sample(i);
            correlation += twice * (self.sample(i - 1) + self.sample(i + 1));
            power += twice * twice;
        }
        if power <= 1e-6 {
            return None;
        }
        let frequency = f64::from(self.rate) * (correlation / power).clamp(-1.0, 1.0).acos() / TAU;
        (1250.0..=2550.0)
            .contains(&frequency)
            .then_some(((frequency - 1500.0) * (255.0 / 800.0)).clamp(0.0, 255.0))
    }

    fn scan(&self, start: u64, span: u64) -> (Vec<f64>, u16) {
        let left = self.index(start);
        let right = self.index(start + span);
        let radius = self.rate.div_ceil(3000) as usize;
        let mut missing = 0_u16;
        let data = (0..WIDTH)
            .map(|x| {
                let center = left + ((2 * x + 1) * (right - left)) / (2 * WIDTH);
                let lo = (left + 1).max(center.saturating_sub(radius));
                let hi = (right - 1).min(center + radius + 1);
                match self.intensity(lo..hi) {
                    Some(value) => value,
                    None => {
                        missing += 1;
                        0.0
                    }
                }
            })
            .collect();
        (data, missing)
    }
}

fn line(
    pcm: &Pcm<'_>,
    mode: Mode,
    timing: &Timing,
    index: u16,
    start: u64,
) -> (Vec<Vec<f64>>, Line) {
    let mut sync = pcm.tone(start + timing.sync, timing.sync_duration, 1200.0);
    let scans: &[(u64, u64)] = match mode {
        Mode::Robot36 => {
            let expected = if index.is_multiple_of(2) {
                1500.0
            } else {
                2300.0
            };
            sync &= pcm.tone(start + 100_000, 4_500, expected);
            &[(12_000, 88_000), (106_000, 44_000)]
        }
        Mode::MartinM1 => &[(299_442, 146_432), (5_434, 146_432), (152_438, 146_432)],
        Mode::ScottieS1 => &[(289_980, 138_240), (1_500, 138_240), (141_240, 138_240)],
    };
    let mut uncertain_components = 0;
    let planes = scans
        .iter()
        .map(|(at, length)| {
            let (plane, uncertain) = pcm.scan(start + at, *length);
            uncertain_components += uncertain;
            plane
        })
        .collect();
    (
        planes,
        Line {
            index,
            start_sample: pcm.index(start),
            sync,
            uncertain_components,
        },
    )
}

fn octet(value: f64) -> u8 {
    value.round_ties_even().clamp(0.0, 255.0) as u8
}

fn append_rgb(output: &mut Vec<u8>, planes: &[Vec<f64>]) {
    for x in 0..WIDTH {
        output.extend(planes.iter().map(|plane| octet(plane[x])));
    }
}

fn append_robot_pair(output: &mut Vec<u8>, even: &[Vec<f64>], odd: &[Vec<f64>]) {
    for image_row in [even, odd] {
        for x in 0..WIDTH {
            // BT.601 limited-range primed luma and the shared colour difference pair.
            let y = (image_row[0][x] - 16.0) * 255.0 / 219.0;
            let cr = (even[1][x] - 128.0) * 255.0 / 224.0;
            let cb = (odd[1][x] - 128.0) * 255.0 / 224.0;
            output.extend([
                octet(y + 1.402 * cr),
                octet(y - 0.344136 * cb - 0.714136 * cr),
                octet(y + 1.772 * cb),
            ]);
        }
    }
}

fn validate(input: &[u8], options: Options, timing: &Timing) -> Result<Slice, OperationError> {
    if !(8000..=48000).contains(&options.sample_rate) || !input.len().is_multiple_of(2) {
        return Err(invalid(
            OP,
            "use whole signed PCM16LE samples at 8000..=48000 Hz",
        ));
    }
    let frames = input.len() / 2;
    if frames > 6 * MIB || frames > options.sample_rate as usize * 120 {
        return Err(spectrum::limit(
            OP,
            "SSTV input exceeds 120 seconds or 6 Mi samples",
        ));
    }
    let slice = options.slice.unwrap_or(Slice {
        first_line: 0,
        line_count: timing.lines,
    });
    let end = slice.first_line.checked_add(slice.line_count);
    if options.start_sample > frames
        || slice.line_count == 0
        || end.is_none_or(|n| n > timing.lines)
        || (slice.first_line != 0 && matches!(options.header, Header::Vis))
        || (matches!(options.mode, Mode::Robot36)
            && (!slice.first_line.is_multiple_of(2) || !slice.line_count.is_multiple_of(2)))
    {
        return Err(invalid(
            OP,
            "SSTV offset, VIS setting or scanline slice is invalid",
        ));
    }
    let taps = 2 * options.sample_rate.div_ceil(3000) as usize + 1;
    let work = usize::from(slice.line_count) * WIDTH * 3 * taps * 5 + 450_000;
    if work > 64 * MIB {
        return Err(spectrum::limit(
            OP,
            "SSTV scan exceeds the signal work budget",
        ));
    }
    Ok(slice)
}

/// Decode one explicit full frame or a caller-aligned set of consecutive lines.
pub fn decode(input: &[u8], options: Options) -> Result<Decoded, OperationError> {
    let timing = options.mode.timing();
    let slice = validate(input, options, &timing)?;
    let pcm = Pcm {
        data: input,
        rate: options.sample_rate,
        start: options.start_sample,
    };
    let lead = if matches!(options.header, Header::Vis) {
        VIS_TIME
    } else {
        0
    };
    let extra_sync = if matches!(options.mode, Mode::ScottieS1) && slice.first_line == 0 {
        9_000
    } else {
        0
    };
    let first = lead + extra_sync;
    let count = usize::from(slice.line_count);
    let end_sample = pcm.index(first + u64::from(slice.line_count) * timing.period);
    let mut report = Report {
        mode: options.mode,
        status: Status::Incomplete,
        sample_rate: options.sample_rate,
        first_line: slice.first_line,
        requested_lines: slice.line_count,
        start_sample: options.start_sample,
        end_sample,
        vis: None,
        lines: Vec::new(),
    };
    if end_sample > input.len() / 2 {
        return Ok(Decoded {
            image: None,
            report,
        });
    }
    if lead != 0 {
        report.vis = pcm.vis();
        if report.vis != Some(timing.vis) {
            report.status = Status::VisMismatch;
            return Ok(Decoded {
                image: None,
                report,
            });
        }
    }
    if extra_sync != 0 && !pcm.tone(lead, extra_sync, 1200.0) {
        report.status = Status::Uncertain;
        return Ok(Decoded {
            image: None,
            report,
        });
    }
    let mut pixels = Vec::with_capacity(WIDTH * count * 3);
    let mut pending = None;
    let mut weak_lines = 0;
    report.lines.reserve(count);
    for row in 0..slice.line_count {
        let (planes, line) = line(
            &pcm,
            options.mode,
            &timing,
            slice.first_line + row,
            first + u64::from(row) * timing.period,
        );
        weak_lines +=
            usize::from(!line.sync || usize::from(line.uncertain_components) > WIDTH / 10);
        report.lines.push(line);
        if matches!(options.mode, Mode::Robot36) {
            if row.is_multiple_of(2) {
                pending = Some(planes);
            } else {
                append_robot_pair(
                    &mut pixels,
                    &pending.take().expect("complete line pairs"),
                    &planes,
                );
            }
        } else {
            append_rgb(&mut pixels, &planes);
        }
    }
    if weak_lines * 10 > count {
        report.status = Status::Uncertain;
        return Ok(Decoded {
            image: None,
            report,
        });
    }
    report.status = Status::Decoded;
    let image = Image::from_samples(
        WIDTH as u32,
        count as u32,
        ColorModel::Rgb,
        pixels,
        Vec::new(),
        Vec::new(),
    )?;
    Ok(Decoded {
        image: Some(image),
        report,
    })
}
