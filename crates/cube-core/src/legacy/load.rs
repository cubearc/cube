//! Inert C64 PRG and Atari XEX address layouts.
use super::layout::{Span, bound, invalid, le16, resource, slice};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    C64Prg,
    AtariXex,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
    #[serde(default)]
    pub reject_overlaps: bool,
    #[serde(default)]
    pub retain_payload: bool,
}

#[derive(Serialize, JsonSchema)]
pub struct Segment {
    pub start: u16,
    pub end_inclusive: u16,
    pub source: Span,
    pub retained_offset: Option<u32>,
    pub overlaps: Vec<Span>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VectorKind {
    Run,
    Init,
}

#[derive(Serialize, JsonSchema)]
pub struct Vector {
    pub kind: VectorKind,
    pub segment: u32,
    pub address: u16,
    pub hex_bytes: String,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: Profile,
    pub segments: Vec<Segment>,
    pub vectors: Vec<Vector>,
}

struct Scan {
    seen: Vec<bool>,
    segments: Vec<Segment>,
    vectors: Vec<Vector>,
    payload: Option<Vec<u8>>,
    reject_overlaps: bool,
}

impl Scan {
    fn segment(
        &mut self,
        profile: Profile,
        start: u16,
        offset: usize,
        bytes: &[u8],
    ) -> Result<(), OperationError> {
        if self.segments.len() == 4096 {
            return Err(resource("load image exceeds 4096 segments"));
        }
        let base = usize::from(start);
        let end = base + bytes.len();
        if bytes.is_empty() || end > 65536 {
            return Err(invalid(offset, "empty or wrapping 16-bit load segment"));
        }
        let mut overlaps = Vec::new();
        let cells = &mut self.seen[base..end];
        for (i, run) in cells.chunk_by(|a, b| a == b).scan(0, |i, run| {
            let value = (*i, run);
            *i += run.len();
            Some(value)
        }) {
            if run[0] {
                if self.reject_overlaps {
                    return Err(invalid(offset + i, "overlapping load segment"));
                }
                overlaps.push(Span::new(base + i, run.len()));
            }
        }
        cells.fill(true);
        let retained_offset = if let Some(payload) = &mut self.payload {
            if payload.len() + bytes.len() > 65536 {
                return Err(resource("retained load payload exceeds 64 KiB"));
            }
            let index = payload.len() as u32;
            payload.extend_from_slice(bytes);
            Some(index)
        } else {
            None
        };
        if matches!(profile, Profile::AtariXex) {
            for (address, kind) in [(0x2e0, VectorKind::Run), (0x2e2, VectorKind::Init)] {
                let lo = base.max(address);
                let hi = end.min(address + 2);
                if lo < hi {
                    self.vectors.push(Vector {
                        kind,
                        segment: self.segments.len() as u32,
                        address: lo as u16,
                        hex_bytes: encoding::hex_encode(&bytes[lo - base..hi - base]),
                    });
                }
            }
        }
        self.segments.push(Segment {
            start,
            end_inclusive: (end - 1) as u16,
            source: Span::new(offset, bytes.len()),
            retained_offset,
            overlaps,
        });
        Ok(())
    }
}

/// Inspect an explicit load layout without applying vector writes.
pub fn inspect(data: &[u8], options: Options) -> Result<(Report, Option<Vec<u8>>), OperationError> {
    bound(data, 1 << 20)?;
    let mut scan = Scan {
        seen: vec![false; 65536],
        segments: Vec::new(),
        vectors: Vec::new(),
        payload: options.retain_payload.then(Vec::new),
        reject_overlaps: options.reject_overlaps,
    };
    let first = le16(data, 0)?;
    match options.profile {
        Profile::C64Prg => scan.segment(options.profile, first, 2, &data[2..])?,
        Profile::AtariXex => {
            if first != 0xffff {
                return Err(invalid(0, "missing Atari XEX marker"));
            }
            let mut offset = 2;
            loop {
                let start = le16(data, offset)?;
                offset += 2;
                if start == 0xffff {
                    continue;
                }
                let limit = le16(data, offset)?;
                offset += 2;
                let length = limit
                    .checked_sub(start)
                    .ok_or_else(|| invalid(offset - 4, "descending XEX address range"))?
                    as usize
                    + 1;
                let segment = slice(data, offset, length)?;
                scan.segment(options.profile, start, offset, segment)?;
                offset += length;
                if offset == data.len() {
                    break;
                }
            }
        }
    }
    Ok((
        Report {
            profile: options.profile,
            segments: scan.segments,
            vectors: scan.vectors,
        },
        scan.payload,
    ))
}
