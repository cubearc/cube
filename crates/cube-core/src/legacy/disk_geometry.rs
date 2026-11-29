//! Inert ATR and caller-described ST disk-image geometry.
use super::layout::{Span, bound, invalid, le16, le32, resource, slice};
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AtrOptions {
    #[schemars(range(min = 1, max = 65536))]
    pub sector: Option<u32>,
}

#[derive(Serialize, JsonSchema)]
pub struct Atr {
    pub sector_bytes: u16,
    pub sector_count: u32,
    pub initial_short_sectors: u8,
    pub paragraphs: u32,
    pub read_only: bool,
    pub header_crc: u32,
    pub data: Span,
    pub selected: Option<Span>,
}

/// Read ATR header geometry and optionally select a one-based logical sector.
pub fn atr(data: &[u8], options: AtrOptions) -> Result<(Atr, Option<&[u8]>), OperationError> {
    bound(data, 16 << 20)?;
    let header = slice(data, 0, 16)?;
    if le16(header, 0)? != 0x0296 {
        return Err(invalid(0, "ATR magic must be 0296"));
    }
    let paragraphs = u32::from(le16(header, 2)?) | (u32::from(header[6]) << 16);
    let length = paragraphs as usize * 16;
    let sector_bytes = le16(header, 4)?;
    if header[15] & !1 != 0 || header[11..15] != [0; 4] {
        return Err(invalid(11, "unsupported ATR reserved fields or flags"));
    }
    if length == 0 || data.len() != 16 + length {
        return Err(invalid(
            2,
            "ATR paragraph count does not match image extent",
        ));
    }
    let (short, rest): (usize, usize) = match sector_bytes {
        128 => (0, length),
        256 if length >= 384 => (3, length - 384),
        _ => {
            return Err(invalid(
                4,
                "ATR requires 128-byte sectors or three short boot sectors before 256-byte sectors",
            ));
        }
    };
    if !rest.is_multiple_of(usize::from(sector_bytes)) {
        return Err(invalid(2, "ATR image ends inside a sector"));
    }
    let sector_count = short + rest / usize::from(sector_bytes);
    if sector_count > 65536 {
        return Err(resource("ATR exceeds 65536 logical sectors"));
    }
    let selected = options
        .sector
        .map(|n| -> Result<Span, OperationError> {
            let index = n
                .checked_sub(1)
                .filter(|n| (*n as usize) < sector_count)
                .ok_or_else(|| invalid(16, "ATR sector is outside the image"))?
                as usize;
            let prefix = index.min(short) * 128;
            let largest = index.saturating_sub(short) * usize::from(sector_bytes);
            Ok(Span::new(
                16 + prefix + largest,
                if index < short {
                    128
                } else {
                    usize::from(sector_bytes)
                },
            ))
        })
        .transpose()?;
    Ok((
        Atr {
            sector_bytes,
            sector_count: sector_count as u32,
            initial_short_sectors: short as u8,
            paragraphs,
            read_only: header[15] == 1,
            header_crc: le32(header, 7)?,
            data: Span::new(16, length),
            selected,
        },
        selected.map(|s| &data[s.offset as usize..(s.offset + s.length) as usize]),
    ))
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StOptions {
    #[schemars(range(min = 1, max = 255))]
    pub tracks: u8,
    #[schemars(range(min = 1, max = 2))]
    pub sides: u8,
    #[schemars(range(min = 1, max = 255))]
    pub sectors_per_track: u8,
    pub bytes_per_sector: u16,
    pub sector: Option<u32>,
}
#[derive(Serialize, JsonSchema)]
pub struct St {
    pub tracks: u8,
    pub sides: u8,
    pub sectors_per_track: u8,
    pub bytes_per_sector: u16,
    pub sectors: u32,
    pub boot_checksum: u16,
    pub data: Span,
    pub selected: Option<Span>,
}

/// Validate caller-supplied geometry against the Atari ST boot BPB, then optionally select a zero-based sector.
pub fn st(data: &[u8], options: StOptions) -> Result<(St, Option<&[u8]>), OperationError> {
    bound(data, 32 << 20)?;
    let size = usize::from(options.bytes_per_sector);
    let sectors =
        u32::from(options.tracks) * u32::from(options.sides) * u32::from(options.sectors_per_track);
    if !matches!(size, 128 | 256 | 512 | 1024 | 2048 | 4096)
        || options.sides > 2
        || sectors == 0
        || sectors > u32::from(u16::MAX)
        || sectors as usize * size != data.len()
    {
        return Err(invalid(
            0,
            "image length does not match supported ST geometry",
        ));
    }
    if le16(data, 11)? != options.bytes_per_sector
        || u32::from(le16(data, 19)?) != sectors
        || le16(data, 24)? != u16::from(options.sectors_per_track)
        || le16(data, 26)? != u16::from(options.sides)
    {
        return Err(invalid(11, "Atari ST BPB does not match caller geometry"));
    }
    let boot_checksum = data[..size]
        .as_chunks::<2>()
        .0
        .iter()
        .fold(0_u16, |sum, bytes| {
            sum.wrapping_add(u16::from_be_bytes(*bytes))
        });
    let selected = options
        .sector
        .map(|index| {
            if index >= sectors {
                Err(invalid(0, "ST sector is outside the image"))
            } else {
                Ok(Span::new(index as usize * size, size))
            }
        })
        .transpose()?;
    Ok((
        St {
            tracks: options.tracks,
            sides: options.sides,
            sectors_per_track: options.sectors_per_track,
            bytes_per_sector: options.bytes_per_sector,
            sectors,
            boot_checksum,
            data: Span::new(0, data.len()),
            selected,
        },
        selected.map(|s| &data[s.offset as usize..(s.offset + s.length) as usize]),
    ))
}
