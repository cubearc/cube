//! Commodore 1541 logical disk, BAM and PRG/SEQ inspection.
use super::{
    layout::{bound, invalid, le16, resource},
    sector::Sector,
};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const SECTORS: usize = 683;
const IMAGE_BYTES: usize = SECTORS * 256;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub entry: Option<u16>,
}

#[derive(Serialize, JsonSchema)]
pub struct Allocation {
    pub track: u8,
    pub free_count: u8,
    pub free_sector_mask: u32,
}

#[derive(Serialize, JsonSchema)]
pub struct Entry {
    pub offset: u32,
    pub file_type: u8,
    pub name_hex: String,
    pub start_track: u8,
    pub start_sector: u8,
    pub declared_blocks: u16,
    pub file_bytes: Option<u32>,
    pub sectors: Vec<Sector>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub bam_sector: Sector,
    pub dos_version: u8,
    pub label_hex: String,
    pub disk_id_hex: String,
    pub bam: Vec<Allocation>,
    pub directory: Vec<Sector>,
    pub entries: Vec<Entry>,
    pub errors: Vec<u8>,
}

fn sector(track: u8, number: u8, link: usize) -> Result<Sector, OperationError> {
    let (base, index, count) = match track {
        1..=17 => (0, track - 1, 21),
        18..=24 => (357, track - 18, 19),
        25..=30 => (490, track - 25, 18),
        31..=35 => (598, track - 31, 17),
        _ => return Err(invalid(link, "D64 track is outside 1 through 35")),
    };
    if number >= count {
        return Err(invalid(link, "D64 sector exceeds its track geometry"));
    }
    Ok(Sector::new(
        track,
        number,
        base + usize::from(index) * usize::from(count) + usize::from(number),
    ))
}

struct Scan<'a> {
    image: &'a [u8],
    visited: [bool; SECTORS],
    selected: Option<u16>,
    file: Option<Vec<u8>>,
}

impl Scan<'_> {
    fn entry(
        &mut self,
        record: &[u8],
        offset: usize,
        index: usize,
    ) -> Result<Entry, OperationError> {
        let file_type = record[0];
        let start_track = record[1];
        let start_sector = record[2];
        let declared_blocks = le16(record, 28)?;
        let mut selected = (self.selected == Some(index as u16)).then(Vec::new);
        let mut sectors = Vec::new();
        let mut file_bytes = None;
        if matches!(file_type & 7, 1 | 2) {
            let mut link = offset + 1;
            let mut track = start_track;
            let mut number = start_sector;
            let mut size = 0;
            loop {
                let address = sector(track, number, link)?;
                let data = address.acquire(self.image, &mut self.visited, link)?;
                sectors.push(address);
                let payload_length = if data[0] == 0 {
                    usize::from(data[1].checked_sub(1).ok_or_else(|| {
                        invalid(
                            address.offset as usize + 1,
                            "invalid D64 final-sector byte count",
                        )
                    })?)
                } else {
                    254
                };
                size += payload_length;
                if let Some(file) = &mut selected {
                    file.extend_from_slice(&data[2..2 + payload_length]);
                }
                if data[0] == 0 {
                    break;
                }
                track = data[0];
                number = data[1];
                link = address.offset as usize;
            }
            if sectors.len() != usize::from(declared_blocks) {
                return Err(invalid(
                    offset + 28,
                    "D64 file block count disagrees with its chain",
                ));
            }
            file_bytes = Some(size as u32);
        } else if selected.is_some() {
            return Err(invalid(offset, "D64 extractable types are SEQ and PRG"));
        }
        if selected.is_some() {
            self.file = selected;
        }
        let name = &record[3..19];
        let length = name.iter().rposition(|&b| b != 0xa0).map_or(0, |i| i + 1);
        Ok(Entry {
            offset: offset as u32,
            file_type,
            name_hex: encoding::hex_encode(&name[..length]),
            start_track,
            start_sector,
            declared_blocks,
            file_bytes,
            sectors,
        })
    }
}

/// Validate fixed geometry and return the directory plus explicitly selected bytes.
pub fn inspect(data: &[u8], options: Options) -> Result<(Report, Option<Vec<u8>>), OperationError> {
    bound(data, 200 << 10)?;
    if ![IMAGE_BYTES, IMAGE_BYTES + SECTORS].contains(&data.len()) {
        return Err(invalid(
            0,
            "D64 requires 683 sectors and an optional 683-byte error table",
        ));
    }
    let (image, errors) = data.split_at(IMAGE_BYTES);
    let mut scan = Scan {
        image,
        visited: [false; SECTORS],
        selected: options.entry,
        file: None,
    };
    let bam_sector = sector(18, 0, 0)?;
    let header = bam_sector.acquire(image, &mut scan.visited, 0)?;
    let base = bam_sector.offset as usize;
    if header[..3] != [18, 1, 0x41] {
        return Err(invalid(base, "expected original 1541 BAM header"));
    }
    let mut bam = Vec::new();
    for (index, record) in header[4..144].as_chunks::<4>().0.iter().enumerate() {
        let mask = u32::from_le_bytes([record[1], record[2], record[3], 0]);
        let track = (index + 1) as u8;
        let maximum = match track {
            1..=17 => 21,
            18..=24 => 19,
            25..=30 => 18,
            _ => 17,
        };
        if mask >> maximum != 0 || mask.count_ones() != u32::from(record[0]) {
            return Err(invalid(
                base + 4 + index * 4,
                "D64 BAM count or sector mask is inconsistent",
            ));
        }
        bam.push(Allocation {
            track,
            free_count: record[0],
            free_sector_mask: mask,
        });
    }
    let mut entries = Vec::new();
    let mut directory = Vec::new();
    let mut link = base;
    let mut number = 1;
    loop {
        let address = sector(18, number, link)?;
        let block = address.acquire(image, &mut scan.visited, link)?;
        directory.push(address);
        let offset = address.offset as usize;
        for (slot, record) in block.as_chunks::<32>().0.iter().enumerate() {
            if record[2] != 0 {
                if entries.len() == 144 {
                    return Err(resource("D64 directory exceeds 144 entries"));
                }
                entries.push(scan.entry(&record[2..], offset + slot * 32 + 2, entries.len())?);
            }
        }
        match block[0] {
            0 => break,
            18 => {
                number = block[1];
                link = offset;
            }
            _ => return Err(invalid(offset, "1541 directory chain leaves track 18")),
        }
    }
    if options.entry.is_some() && scan.file.is_none() {
        return Err(invalid(base, "D64 directory selection does not exist"));
    }
    Ok((
        Report {
            bam_sector,
            dos_version: header[2],
            label_hex: encoding::hex_encode(&header[0x90..0xa0]),
            disk_id_hex: encoding::hex_encode(&header[0xa2..0xa4]),
            bam,
            directory,
            entries,
            errors: errors.to_vec(),
        },
        scan.file,
    ))
}
