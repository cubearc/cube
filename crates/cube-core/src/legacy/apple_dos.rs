//! Sector-order-aware Apple DOS 3.3 disk inspection.
use super::{
    layout::{invalid, le16, resource},
    sector::Sector,
};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const SECTORS: usize = 560;
const DOS_TO_PRODOS: [u8; 16] = [0, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 15];

#[derive(Clone, Copy, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    #[default]
    Dos,
    Prodos,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default)]
    pub sector_order: Order,
    pub entry: Option<u16>,
}

#[derive(Serialize, JsonSchema)]
pub struct Entry {
    pub offset: u32,
    pub file_type: u8,
    pub locked: bool,
    pub name_hex: String,
    pub declared_sectors: u16,
    pub lists: Vec<Sector>,
    pub data: Vec<Option<Sector>>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub sector_order: Order,
    pub vtoc: Sector,
    pub dos_version: u8,
    pub volume: u8,
    pub catalog: Vec<Sector>,
    pub entries: Vec<Entry>,
}

struct Scan<'a> {
    image: &'a [u8],
    order: Order,
    visited: [bool; SECTORS],
    selected: Option<u16>,
    file: Option<Vec<u8>>,
}

impl Scan<'_> {
    fn visit(
        &mut self,
        track: u8,
        sector: u8,
        link: usize,
    ) -> Result<(Sector, &[u8]), OperationError> {
        if track >= 35 || sector >= 16 {
            return Err(invalid(
                link,
                "Apple DOS track/sector link exceeds geometry",
            ));
        }
        let physical = match self.order {
            Order::Dos => sector,
            Order::Prodos => DOS_TO_PRODOS[usize::from(sector)],
        };
        let address = Sector::new(
            track,
            sector,
            usize::from(track) * 16 + usize::from(physical),
        );
        let data = address.acquire(self.image, &mut self.visited, link)?;
        Ok((address, data))
    }

    fn entry(
        &mut self,
        record: &[u8; 35],
        offset: usize,
        slots: usize,
        index: usize,
    ) -> Result<Entry, OperationError> {
        let mut track = record[0];
        let mut number = record[1];
        let mut link = offset;
        let declared_sectors = le16(record, 33)?;
        let mut lists = Vec::new();
        let mut sectors = Vec::new();
        let mut payload = (self.selected == Some(index as u16)).then(Vec::new);
        loop {
            let (address, bytes) = self.visit(track, number, link)?;
            let mut list = [0; 256];
            list.copy_from_slice(bytes);
            lists.push(address);
            let start = usize::from(le16(&list, 5)?);
            if start != (lists.len() - 1) * slots || start >= SECTORS {
                return Err(invalid(
                    address.offset as usize + 5,
                    "unexpected or excessive Apple DOS file-sector index",
                ));
            }
            let remaining = (SECTORS - start).min(slots);
            for (n, pair) in list[12..12 + slots * 2]
                .as_chunks::<2>()
                .0
                .iter()
                .enumerate()
            {
                if *pair == [0, 0] {
                    continue;
                }
                let pair_offset = address.offset as usize + 12 + n * 2;
                if n >= remaining {
                    return Err(invalid(
                        pair_offset,
                        "Apple DOS file-sector index exceeds disk",
                    ));
                }
                let (sector, block) = self.visit(pair[0], pair[1], pair_offset)?;
                if let Some(bytes) = &mut payload {
                    bytes.resize((start + n + 1) * 256, 0);
                    bytes[(start + n) * 256..].copy_from_slice(block);
                }
                sectors.resize(start + n + 1, None);
                sectors[start + n] = Some(sector);
            }
            if list[1] == 0 {
                if list[2] != 0 {
                    return Err(invalid(
                        address.offset as usize + 2,
                        "invalid Apple DOS list terminator",
                    ));
                }
                break;
            }
            link = address.offset as usize + 1;
            track = list[1];
            number = list[2];
        }
        if usize::from(declared_sectors) != lists.len() + sectors.iter().flatten().count() {
            return Err(invalid(
                offset + 33,
                "Apple DOS sector count disagrees with file chains",
            ));
        }
        if payload.is_some() {
            self.file = payload;
        }
        let name = &record[3..33];
        let length = name.iter().rposition(|&b| b != 0xa0).map_or(0, |i| i + 1);
        Ok(Entry {
            offset: offset as u32,
            file_type: record[2] & 127,
            locked: record[2] >= 128,
            name_hex: encoding::hex_encode(&name[..length]),
            declared_sectors,
            lists,
            data: sectors,
        })
    }
}

/// Return catalog and exact allocated file sectors, filling internal sparse sectors with zeros.
pub fn inspect(data: &[u8], options: Options) -> Result<(Report, Option<Vec<u8>>), OperationError> {
    if data.len() != SECTORS * 256 {
        return Err(invalid(0, "Apple DOS 3.3 requires exactly 143360 bytes"));
    }
    let mut scan = Scan {
        image: data,
        order: options.sector_order,
        visited: [false; SECTORS],
        selected: options.entry,
        file: None,
    };
    let (vtoc, bytes) = scan.visit(17, 0, 0)?;
    let (mut track, mut sector, dos_version, volume, slots) = (
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[6],
        usize::from(bytes[39]),
    );
    if dos_version != 3 || slots != 122 || bytes[52..56] != [35, 16, 0, 1] {
        return Err(invalid(
            vtoc.offset as usize,
            "unsupported Apple DOS 3.3 VTOC",
        ));
    }
    let mut catalog = Vec::new();
    let mut entries = Vec::new();
    let mut link = vtoc.offset as usize + 1;
    while track != 0 {
        if catalog.len() == 15 {
            return Err(resource("Apple DOS catalog exceeds 15 sectors"));
        }
        let (address, bytes) = scan.visit(track, sector, link)?;
        let mut block = [0; 256];
        block.copy_from_slice(bytes);
        catalog.push(address);
        for (i, record) in block[11..].as_chunks::<35>().0.iter().enumerate() {
            if !matches!(record[0], 0 | 255) {
                entries.push(scan.entry(
                    record,
                    address.offset as usize + 11 + i * 35,
                    slots,
                    entries.len(),
                )?);
            }
        }
        track = block[1];
        sector = block[2];
        link = address.offset as usize + 1;
    }
    if sector != 0 {
        return Err(invalid(link, "invalid Apple DOS catalog terminator"));
    }
    if options.entry.is_some() && scan.file.is_none() {
        return Err(invalid(link, "Apple DOS file selection does not exist"));
    }
    Ok((
        Report {
            sector_order: options.sector_order,
            vtoc,
            dos_version,
            volume,
            catalog,
            entries,
        },
        scan.file,
    ))
}
