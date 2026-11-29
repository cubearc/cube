//! Shared sector evidence and ownership checks for fixed-size disk profiles.
use super::layout::invalid;
use crate::errors::OperationError;
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Clone, Copy, Serialize, JsonSchema)]
pub struct Sector {
    pub track: u8,
    pub sector: u8,
    pub offset: u32,
}

impl Sector {
    pub(super) fn new(track: u8, sector: u8, index: usize) -> Self {
        Self {
            track,
            sector,
            offset: (index * 256) as u32,
        }
    }

    pub(super) fn acquire<'a>(
        self,
        image: &'a [u8],
        visited: &mut [bool],
        link: usize,
    ) -> Result<&'a [u8], OperationError> {
        let start = self.offset as usize;
        let used = &mut visited[start / 256];
        if *used {
            return Err(invalid(link, "disk sector chain has a cycle or cross-link"));
        }
        *used = true;
        Ok(&image[start..start + 256])
    }
}
