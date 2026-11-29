//! Bounded FAT12 and FAT16 short-name volume inspection.
use super::layout::{Span, bound, invalid, le16, le32, resource, slice};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub partition_offset: u32,
    pub entry: Option<u32>,
}

#[derive(Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Fat12,
    Fat16,
}

#[derive(Serialize, JsonSchema)]
pub struct Entry {
    pub source: Span,
    pub parent: Option<u32>,
    pub name: String,
    pub name_hex: String,
    pub attributes: u8,
    pub directory: bool,
    pub first_cluster: u16,
    pub cluster_count: u16,
    pub size: u32,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: Profile,
    pub volume: Span,
    pub fat: Span,
    pub fat_copies: u8,
    pub root: Span,
    pub data_offset: u32,
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub cluster_count: u16,
    pub entries: Vec<Entry>,
}

struct Volume<'a> {
    image: &'a [u8],
    partition: usize,
    fat: &'a [u8],
    cluster_bytes: usize,
    occupied: Vec<bool>,
    entries: Vec<Entry>,
    report: Report,
    selected: Option<u32>,
    extract: Option<Vec<u8>>,
}

impl Volume<'_> {
    fn fat_value(&self, cluster: usize) -> Result<u16, OperationError> {
        match self.report.profile {
            Profile::Fat12 => {
                let pair = le16(self.fat, cluster + cluster / 2)?;
                Ok(if cluster.is_multiple_of(2) {
                    pair & 0xfff
                } else {
                    pair >> 4
                })
            }
            Profile::Fat16 => le16(self.fat, cluster * 2),
        }
    }

    fn chain(&mut self, start: u16, origin: usize) -> Result<Vec<usize>, OperationError> {
        let mut result = Vec::new();
        let mut cluster = start;
        let reserved = match self.report.profile {
            Profile::Fat12 => 0xff0,
            Profile::Fat16 => 0xfff0,
        };
        loop {
            let number = usize::from(cluster);
            let Some(used) = self
                .occupied
                .get_mut(number)
                .filter(|_| cluster >= 2 && cluster < reserved)
            else {
                return Err(invalid(
                    origin,
                    "FAT chain references a free, reserved, bad or missing cluster",
                ));
            };
            if *used {
                return Err(invalid(origin, "FAT chain has a cycle or shared cluster"));
            }
            *used = true;
            result.push(self.report.data_offset as usize + (number - 2) * self.cluster_bytes);
            cluster = self.fat_value(number)?;
            if cluster >= reserved + 8 {
                return Ok(result);
            }
        }
    }

    fn directory(
        &mut self,
        regions: &[Span],
        parent: Option<u32>,
        depth: u8,
    ) -> Result<(), OperationError> {
        for region in regions {
            let start = region.offset as usize;
            let bytes = slice(self.image, start, region.length as usize)?;
            for (slot, record) in bytes.as_chunks::<32>().0.iter().enumerate() {
                let offset = start + slot * 32;
                match record[0] {
                    0 => return Ok(()),
                    0xe5 | b'.' => continue,
                    _ if record[11] & 8 != 0 => continue,
                    _ => self.entry(record, offset, parent, depth)?,
                }
            }
        }
        Ok(())
    }

    fn entry(
        &mut self,
        record: &[u8],
        offset: usize,
        parent: Option<u32>,
        depth: u8,
    ) -> Result<(), OperationError> {
        if self.entries.len() == 10000 {
            return Err(resource("FAT volume exceeds 10000 entries"));
        }
        let absolute = offset + self.partition;
        let attrs = record[11];
        let directory = attrs & 16 != 0;
        let cluster = le16(record, 26)?;
        let size = le32(record, 28)?;
        if le16(record, 20)? != 0 || attrs & 0xc0 != 0 || (directory && size != 0) {
            return Err(invalid(absolute, "unsupported short FAT entry fields"));
        }
        let chain = if cluster == 0 && size == 0 && !directory {
            Vec::new()
        } else {
            self.chain(cluster, absolute)?
        };
        if !directory && (size as usize).div_ceil(self.cluster_bytes) != chain.len() {
            return Err(invalid(
                absolute,
                "FAT file size disagrees with its cluster chain",
            ));
        }
        let name = short_name(&record[..11], absolute)?;
        let id = self.entries.len() as u32;
        self.entries.push(Entry {
            source: Span::new(absolute, 32),
            parent,
            name,
            name_hex: encoding::hex_encode(&record[..11]),
            attributes: attrs,
            directory,
            first_cluster: cluster,
            cluster_count: chain.len() as u16,
            size,
        });
        if self.selected == Some(id) {
            if directory {
                return Err(invalid(absolute, "FAT selection is a directory"));
            }
            if size > 16 << 20 {
                return Err(resource("selected FAT file exceeds 16 MiB"));
            }
            let mut bytes = Vec::with_capacity(size as usize);
            for sector in &chain {
                let count = (size as usize - bytes.len()).min(self.cluster_bytes);
                bytes.extend_from_slice(slice(self.image, *sector, count)?);
            }
            self.extract = Some(bytes);
        }
        if directory {
            if depth == 16 {
                return Err(resource("FAT directory depth exceeds 16"));
            }
            let regions: Vec<_> = chain
                .into_iter()
                .map(|index| Span::new(index, self.cluster_bytes))
                .collect();
            self.directory(&regions, Some(id), depth + 1)?;
        }
        Ok(())
    }
}

fn short_name(record: &[u8], offset: usize) -> Result<String, OperationError> {
    let mut bytes = [0; 11];
    bytes.copy_from_slice(record);
    if bytes[0] == 5 {
        bytes[0] = 0xe5;
    }
    let name_len = bytes[..8]
        .iter()
        .rposition(|&byte| byte != b' ')
        .map_or(0, |n| n + 1);
    let name = &bytes[..name_len];
    let ext_start = &bytes[8..];
    let ext_len = ext_start
        .iter()
        .rposition(|&byte| byte != b' ')
        .map_or(0, |n| n + 1);
    let ext = &ext_start[..ext_len];
    if name.is_empty()
        || name
            .iter()
            .chain(ext.iter())
            .any(|&b| b < 32 || b"\"*+,./:;<=>?[\\]| ".contains(&b))
    {
        return Err(invalid(offset, "invalid FAT 8.3 name"));
    }
    let mut result = encoding::code_page::decode(name, encoding::code_page::Profile::Cp437)?;
    if !ext.is_empty() {
        result.push('.');
        result.push_str(&encoding::code_page::decode(
            ext,
            encoding::code_page::Profile::Cp437,
        )?);
    }
    Ok(result)
}

/// Read a FAT volume at the caller's exact byte offset.
pub fn inspect(data: &[u8], options: Options) -> Result<(Report, Option<Vec<u8>>), OperationError> {
    bound(data, 32 << 20)?;
    let partition = options.partition_offset as usize;
    let sector = slice(data, partition, 512)?;
    let bps = usize::from(le16(sector, 11)?);
    let spc = usize::from(sector[13]);
    let reserved = usize::from(le16(sector, 14)?);
    let fat_copies = usize::from(sector[16]);
    let root_entries = usize::from(le16(sector, 17)?);
    let total16 = usize::from(le16(sector, 19)?);
    let total32 = le32(sector, 32)? as usize;
    let media = sector[21];
    let fat_sectors = usize::from(le16(sector, 22)?);
    if sector[510..512] != [0x55, 0xaa]
        || !matches!(bps, 512 | 1024 | 2048 | 4096)
        || !spc.is_power_of_two()
        || bps * spc > 32768
        || reserved == 0
        || !(1..=2).contains(&fat_copies)
        || root_entries == 0
        || fat_sectors == 0
        || !matches!(media, 0xf0 | 0xf8..=0xff)
        || (total16 != 0 && total32 != 0)
    {
        return Err(invalid(
            partition + 11,
            "invalid FAT12/FAT16 boot parameter block",
        ));
    }
    let total = total16.max(total32);
    let data_start = reserved + fat_copies * fat_sectors + (root_entries * 32).div_ceil(bps);
    let clusters = total
        .checked_sub(data_start)
        .map(|n| n / spc)
        .filter(|&n| (1..65525).contains(&n))
        .ok_or_else(|| {
            invalid(
                partition + 19,
                "volume is outside FAT12/FAT16 cluster range",
            )
        })?;
    let image_len = total
        .checked_mul(bps)
        .ok_or_else(|| invalid(partition + 19, "FAT volume length overflow"))?;
    let image = slice(data, partition, image_len)?;
    let profile = if clusters < 4085 {
        Profile::Fat12
    } else {
        Profile::Fat16
    };
    let fat_start = reserved * bps;
    let fat_length = fat_sectors * bps;
    let fat = slice(image, fat_start, fat_length)?;
    let root_start = fat_start + fat_length * fat_copies;
    for copy in 1..fat_copies {
        let start = fat_start + copy * fat_length;
        if slice(image, start, fat_length)? != fat {
            return Err(invalid(partition + start, "FAT copies differ"));
        }
    }
    let root = Span::new(root_start, root_entries * 32);
    let mut volume = Volume {
        image,
        partition,
        fat,
        cluster_bytes: bps * spc,
        occupied: vec![false; clusters + 2],
        entries: Vec::new(),
        selected: options.entry,
        extract: None,
        report: Report {
            profile,
            volume: Span::new(partition, image_len),
            fat: Span::new(partition + fat_start, fat_length),
            fat_copies: fat_copies as u8,
            root: Span::new(partition + root_start, root_entries * 32),
            data_offset: (data_start * bps) as u32,
            bytes_per_sector: bps as u16,
            sectors_per_cluster: spc as u8,
            cluster_count: clusters as u16,
            entries: Vec::new(),
        },
    };
    let first = match profile {
        Profile::Fat12 => 0xf00,
        Profile::Fat16 => 0xff00,
    };
    let status = volume.fat_value(1)?;
    if volume.fat_value(0)? != (first | u16::from(media))
        || match profile {
            Profile::Fat12 => status < 0xff8,
            Profile::Fat16 => status & 0x3fff != 0x3fff,
        }
    {
        return Err(invalid(
            partition + fat_start,
            "invalid reserved FAT table entries",
        ));
    }
    volume.fat_value(clusters + 1)?;
    volume.directory(&[root], None, 0)?;
    if options.entry.is_some() && volume.extract.is_none() {
        return Err(invalid(
            partition + root_start,
            "FAT file selection does not exist",
        ));
    }
    volume.report.data_offset += options.partition_offset;
    volume.report.entries = volume.entries;
    Ok((volume.report, volume.extract))
}
