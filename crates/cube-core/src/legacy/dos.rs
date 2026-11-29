//! Read-only DOS flat image and original MZ header inspection.
use super::layout::{Span, bound, invalid, le16, le32, resource, slice};
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    Com,
    Mz,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
}

#[derive(Serialize, JsonSchema)]
pub struct Address {
    pub segment: u16,
    pub offset: u16,
}

#[derive(Serialize, JsonSchema)]
pub struct Relocation {
    pub target: Address,
    pub load_offset: u32,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Report {
    Com {
        load_image: Span,
        load_start: u32,
        load_end_exclusive: u32,
    },
    Mz {
        header: Span,
        declared_length: u32,
        trailing_length: u32,
        load_image: Span,
        entry: Address,
        stack: Address,
        minimum_extra_paragraphs: u16,
        maximum_extra_paragraphs: u16,
        relocation_table: Option<Span>,
        relocations: Vec<Relocation>,
        pe_header_offset: Option<u32>,
    },
}

/// Return file layout and address evidence without loading or relocating it.
pub fn inspect(data: &[u8], profile: Profile) -> Result<Report, OperationError> {
    match profile {
        Profile::Mz => mz(data),
        Profile::Com => {
            bound(data, 65280)?;
            if data.is_empty() {
                return Err(invalid(0, "empty COM image"));
            }
            Ok(Report::Com {
                load_image: Span::new(0, data.len()),
                load_start: 256,
                load_end_exclusive: 256 + data.len() as u32,
            })
        }
    }
}

fn mz(data: &[u8]) -> Result<Report, OperationError> {
    bound(data, 16 << 20)?;
    let prefix = slice(data, 0, 28)?;
    if &prefix[..2] != b"MZ" {
        return Err(invalid(0, "missing DOS MZ signature"));
    }
    let last = usize::from(le16(prefix, 2)?);
    let pages = usize::from(le16(prefix, 4)?);
    if pages == 0 || last >= 512 {
        return Err(invalid(2, "invalid DOS page count or partial page"));
    }
    let declared = (pages - 1) * 512 + if last == 0 { 512 } else { last };
    let header = usize::from(le16(prefix, 8)?) * 16;
    if !(28..=declared).contains(&header) || declared > data.len() {
        return Err(invalid(
            8,
            "MZ header or declared length exceeds its extent",
        ));
    }
    let count = usize::from(le16(prefix, 6)?);
    let table = usize::from(le16(prefix, 24)?);
    if count > 0 && (table < 28 || table + count * 4 > header) {
        return Err(invalid(24, "MZ relocation table exceeds the header"));
    }
    let load_length = declared - header;
    // The shortest serialized relocation entry occupies 52 bytes.
    if count > (1 << 20) / 52 {
        return Err(resource("MZ relocation report exceeds 1 MiB"));
    }
    let mut relocations = Vec::with_capacity(count);
    for index in 0..count {
        let position = table + index * 4;
        let offset = le16(data, position)?;
        let segment = le16(data, position + 2)?;
        let load_offset = usize::from(segment) * 16 + usize::from(offset);
        if load_offset + 2 > load_length {
            return Err(invalid(
                position,
                "MZ relocation word exceeds the load image",
            ));
        }
        relocations.push(Relocation {
            target: Address { segment, offset },
            load_offset: load_offset as u32,
        });
    }
    let pe_header_offset = if header >= 64 && (count == 0 || table >= 64) {
        let offset = le32(data, 60)?;
        (offset >= 64
            && data
                .get(offset as usize..)
                .is_some_and(|tail| tail.starts_with(b"PE\0\0")))
        .then_some(offset)
    } else {
        None
    };
    Ok(Report::Mz {
        header: Span::new(0, header),
        declared_length: declared as u32,
        trailing_length: (data.len() - declared) as u32,
        load_image: Span::new(header, load_length),
        entry: Address {
            segment: le16(prefix, 22)?,
            offset: le16(prefix, 20)?,
        },
        stack: Address {
            segment: le16(prefix, 14)?,
            offset: le16(prefix, 16)?,
        },
        minimum_extra_paragraphs: le16(prefix, 10)?,
        maximum_extra_paragraphs: le16(prefix, 12)?,
        relocation_table: (count > 0).then(|| Span::new(table, count * 4)),
        relocations,
        pe_header_offset,
    })
}
