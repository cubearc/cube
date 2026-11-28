//! Strict SMF chunk grammar with ordered raw events and canonical MIDI VLQs.
use super::{invalid, limit};
use crate::{errors::OperationError, operations::contracts::values::Bytes};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::ops::Range;

pub const MAX_INPUT: usize = 16 << 20;
pub const MAX_VLQ: u32 = 0x0fff_ffff;
const MAX_EVENTS: usize = 65_536;
const MAX_PAYLOAD: usize = 1 << 20;

#[derive(Debug, Serialize, JsonSchema)]
pub struct Vlq {
    pub value: u32,
    pub consumed: usize,
}

/// Decode one canonical MIDI VLQ at the start of the supplied slice.
pub fn decode_vlq(source: &[u8]) -> Result<Vlq, OperationError> {
    if source.first() == Some(&0x80) {
        return Err(invalid("noncanonical MIDI VLQ"));
    }
    let mut value = 0;
    for (index, byte) in source.iter().take(4).enumerate() {
        value = (value << 7) | u32::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Ok(Vlq {
                value,
                consumed: index + 1,
            });
        }
    }
    Err(invalid("MIDI VLQ is truncated or exceeds four bytes"))
}

/// Encode a 28-bit integer in shortest MIDI VLQ form.
pub fn encode_vlq(mut value: u32) -> Result<Vec<u8>, OperationError> {
    if value > MAX_VLQ {
        return Err(invalid("MIDI VLQ value exceeds 28 bits"));
    }
    let mut buffer = [0_u8; 4];
    let mut start = 3;
    buffer[start] = (value & 0x7f) as u8;
    value >>= 7;
    while value != 0 {
        start -= 1;
        buffer[start] = ((value & 0x7f) | 0x80) as u8;
        value >>= 7;
    }
    Ok(buffer[start..].to_vec())
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Division {
    Ppqn {
        #[schemars(range(min = 1, max = 32767))]
        ticks_per_quarter: u16,
    },
    Smpte {
        frames_per_second: u8,
        #[schemars(range(min = 1))]
        ticks_per_frame: u8,
    },
}

impl Division {
    pub(super) fn validate(self) -> Result<Self, OperationError> {
        match self {
            Self::Ppqn { ticks_per_quarter } if (1..=32767).contains(&ticks_per_quarter) => {
                Ok(self)
            }
            Self::Smpte {
                frames_per_second: 24 | 25 | 29 | 30,
                ticks_per_frame: 1..=255,
            } => Ok(self),
            _ => Err(invalid("invalid SMF timing division")),
        }
    }

    fn parse(raw: [u8; 2]) -> Result<Self, OperationError> {
        let (high, low) = (raw[0], raw[1]);
        if high & 0x80 == 0 {
            Self::Ppqn {
                ticks_per_quarter: u16::from_be_bytes(raw),
            }
            .validate()
        } else {
            Self::Smpte {
                frames_per_second: 256_u16.wrapping_sub(u16::from(high)) as u8,
                ticks_per_frame: low,
            }
            .validate()
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct Header {
    pub format: u16,
    pub track_count: u16,
    pub division: Division,
    pub extra: Bytes,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Message {
    Channel {
        status: u8,
        running_status: bool,
        data: Vec<u8>,
    },
    Meta {
        meta_type: u8,
        payload: Bytes,
    },
    SysEx {
        status: u8,
        payload: Bytes,
    },
}

#[derive(Serialize, JsonSchema)]
pub struct Event {
    pub offset: usize,
    pub delta: u32,
    pub tick: u64,
    pub message: Message,
}

#[derive(Serialize, JsonSchema)]
pub struct Track {
    pub index: usize,
    pub offset: usize,
    pub length: usize,
    pub events: Vec<Event>,
}

#[derive(Serialize, JsonSchema)]
pub struct File {
    pub header: Header,
    pub tracks: Vec<Track>,
}

struct Reader<'a> {
    data: &'a [u8],
    position: usize,
    origin: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], origin: usize) -> Self {
        Self {
            data,
            position: 0,
            origin,
        }
    }
    fn offset(&self) -> usize {
        self.origin + self.position
    }
    fn remaining(&self) -> &'a [u8] {
        &self.data[self.position..]
    }
    fn take(&mut self, count: usize) -> Result<&'a [u8], OperationError> {
        let result = self
            .remaining()
            .get(..count)
            .ok_or_else(|| invalid("truncated SMF data").offset(self.offset() as u64))?;
        self.position += count;
        Ok(result)
    }
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], OperationError> {
        Ok(self.take(N)?.try_into().expect("fixed count"))
    }
    fn chunk(&mut self, tag: &[u8; 4]) -> Result<Range<usize>, OperationError> {
        let offset = self.offset();
        if &self.fixed::<4>()? != tag {
            return Err(invalid("unexpected SMF chunk identifier").offset(offset as u64));
        }
        let length = u32::from_be_bytes(self.fixed()?) as usize;
        let body = self.position;
        self.take(length)?;
        Ok(body..self.position)
    }
    fn vlq(&mut self) -> Result<u32, OperationError> {
        let result =
            decode_vlq(self.remaining()).map_err(|error| error.offset(self.offset() as u64))?;
        self.position += result.consumed;
        Ok(result.value)
    }
}

enum Borrowed<'a> {
    Channel(u8, bool, &'a [u8]),
    Meta(u8, &'a [u8]),
    SysEx(u8, &'a [u8]),
}

impl Borrowed<'_> {
    fn size(&self) -> usize {
        match self {
            Self::Channel(..) => 0,
            Self::Meta(_, data) | Self::SysEx(_, data) => data.len(),
        }
    }
    fn into_event(self) -> Message {
        match self {
            Self::Channel(status, running_status, data) => Message::Channel {
                status,
                running_status,
                data: data.to_vec(),
            },
            Self::Meta(meta_type, data) => Message::Meta {
                meta_type,
                payload: Bytes {
                    data: data.to_vec(),
                },
            },
            Self::SysEx(status, data) => Message::SysEx {
                status,
                payload: Bytes {
                    data: data.to_vec(),
                },
            },
        }
    }
}

fn event<'a>(
    reader: &mut Reader<'a>,
    running: &mut Option<u8>,
) -> Result<Borrowed<'a>, OperationError> {
    let offset = reader.offset() as u64;
    let first = *reader
        .remaining()
        .first()
        .ok_or_else(|| invalid("missing MIDI event").offset(offset))?;
    if first < 0xf0 {
        let is_running = first < 0x80;
        let status = if is_running {
            running.ok_or_else(|| invalid("channel data requires running status").offset(offset))?
        } else {
            reader.take(1)?;
            *running = Some(first);
            first
        };
        let length = if matches!(status >> 4, 0xc | 0xd) {
            1
        } else {
            2
        };
        let data = reader.take(length)?;
        if data.iter().any(|value| *value >= 0x80) {
            return Err(invalid("channel data must be seven bit").offset(offset));
        }
        return Ok(Borrowed::Channel(status, is_running, data));
    }
    reader.take(1)?;
    *running = None;
    match first {
        0xff => {
            let [meta] = reader.fixed()?;
            let length = reader.vlq()? as usize;
            let data = reader.take(length)?;
            if meta >= 0x80
                || (meta == 0x2f && length != 0)
                || (meta == 0x51 && (length != 3 || data == [0, 0, 0]))
            {
                return Err(invalid("invalid MIDI meta event type or length").offset(offset));
            }
            Ok(Borrowed::Meta(meta, data))
        }
        0xf0 | 0xf7 => {
            let length = reader.vlq()? as usize;
            Ok(Borrowed::SysEx(first, reader.take(length)?))
        }
        _ => Err(invalid("status is unsupported in a Standard MIDI track").offset(offset)),
    }
}

fn walk_track(
    data: &[u8],
    start: usize,
    mut visit: impl FnMut(usize, u32, u64, Borrowed<'_>) -> Result<(), OperationError>,
) -> Result<(), OperationError> {
    let mut reader = Reader::new(data, start);
    let mut running = None;
    let mut tick = 0_u64;
    while !reader.remaining().is_empty() {
        let offset = reader.offset();
        let delta = reader.vlq()?;
        tick = tick
            .checked_add(u64::from(delta))
            .ok_or_else(|| invalid("MIDI tick overflows").offset(offset as u64))?;
        let message = event(&mut reader, &mut running)?;
        let end = matches!(message, Borrowed::Meta(0x2f, _));
        visit(offset, delta, tick, message)?;
        if end {
            return if reader.remaining().is_empty() {
                Ok(())
            } else {
                Err(invalid("data follows End of Track").offset(reader.offset() as u64))
            };
        }
    }
    Err(invalid("track has no End of Track event").offset(reader.offset() as u64))
}

/// Read SMF format 0, 1 or 2. Validate all event bounds before retaining payloads.
pub fn parse(data: &[u8]) -> Result<File, OperationError> {
    if data.len() > MAX_INPUT {
        return Err(limit("SMF input exceeds 16 MiB"));
    }
    let mut reader = Reader::new(data, 0);
    let header = reader.chunk(b"MThd")?;
    let mut fields = Reader::new(&data[header.clone()], header.start);
    let format = u16::from_be_bytes(fields.fixed()?);
    let track_count = u16::from_be_bytes(fields.fixed()?);
    let division = Division::parse(fields.fixed()?)
        .map_err(|error| error.offset((header.start + 4) as u64))?;
    if format > 2 || track_count == 0 || (format == 0 && track_count != 1) {
        return Err(invalid("invalid SMF format or track count"));
    }
    if track_count > 256 {
        return Err(limit("SMF exceeds 256 tracks"));
    }

    let mut total_payload = fields.remaining().len();
    let mut total_events = 0;
    let mut ranges = Vec::with_capacity(track_count as usize);
    for _ in 0..track_count {
        let range = reader.chunk(b"MTrk")?;
        let mut count = 0;
        walk_track(&data[range.clone()], range.start, |_, _, _, message| {
            total_payload += message.size();
            count += 1;
            total_events += 1;
            if total_events > MAX_EVENTS
                || total_payload > MAX_PAYLOAD
                || data.len() + total_events > MAX_INPUT
            {
                return Err(limit(
                    "SMF exceeds its event, opaque-payload or two-pass work limit",
                ));
            }
            Ok(())
        })?;
        ranges.push((range, count));
    }
    if !reader.remaining().is_empty() {
        return Err(invalid("data follows the declared tracks").offset(reader.offset() as u64));
    }
    let mut tracks = Vec::with_capacity(ranges.len());
    for (index, (range, count)) in ranges.into_iter().enumerate() {
        let mut events = Vec::with_capacity(count);
        walk_track(
            &data[range.clone()],
            range.start,
            |offset, delta, tick, message| {
                events.push(Event {
                    offset,
                    delta,
                    tick,
                    message: message.into_event(),
                });
                Ok(())
            },
        )?;
        tracks.push(Track {
            index,
            offset: range.start,
            length: range.len(),
            events,
        });
    }
    Ok(File {
        header: Header {
            format,
            track_count,
            division,
            extra: Bytes {
                data: fields.remaining().to_vec(),
            },
        },
        tracks,
    })
}
