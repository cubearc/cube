//! Latin-square and Sudoku validation with ordered coordinate evidence.
use super::{MIB, Options, Result, limit};
use crate::formal_work::{Stop, Work, check_bytes, invalid, parameter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    #[schemars(range(min = 1, max = 64))]
    pub size: u8,
    #[schemars(length(max = 4096))]
    pub cells: Vec<i32>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(tag = "profile", rename_all = "snake_case", deny_unknown_fields)]
pub enum Layout {
    #[default]
    Standard9x9,
    Explicit {
        #[schemars(length(max = 64))]
        regions: Vec<Region>,
    },
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Region(#[schemars(length(max = 64))] pub Vec<u16>);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Complete,
    Partial,
    Invalid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, JsonSchema)]
pub struct Cell {
    pub row: usize,
    pub column: usize,
}

#[derive(Debug, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Issue {
    OutOfRange { cell: Cell, value: i32 },
    DuplicateRow { cell: Cell, first: Cell, value: i32 },
    DuplicateColumn { cell: Cell, first: Cell, value: i32 },
    DuplicateRegion { cell: Cell, first: Cell, value: i32 },
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub size: usize,
    pub status: Status,
    pub empty_cells: usize,
    pub issues: Vec<Issue>,
}

fn cell(index: usize, size: usize) -> Cell {
    Cell {
        row: index / size,
        column: index % size,
    }
}

fn regions(layout: &Layout, size: usize, work: &mut Work<'_>) -> Result<Vec<usize>> {
    work.charge(size * size).map_err(Stop::error)?;
    match layout {
        Layout::Standard9x9 if size == 9 => Ok((0..81).map(|i| i / 27 * 3 + i % 9 / 3).collect()),
        Layout::Standard9x9 => {
            Err(parameter("standard9x9 requires a grid of size nine").parameter("layout"))
        }
        Layout::Explicit { regions } => {
            if regions.len() != size || regions.iter().any(|r| r.0.len() != size) {
                return Err(
                    parameter("a Sudoku partition requires size regions of size cells")
                        .parameter("layout"),
                );
            }
            let mut membership = vec![usize::MAX; size * size];
            for (region, members) in regions.iter().enumerate() {
                for &member in &members.0 {
                    let entry = membership
                        .get_mut(usize::from(member))
                        .filter(|entry| **entry == usize::MAX)
                        .ok_or_else(|| {
                            parameter("Sudoku cell is repeated or outside the grid")
                                .parameter("layout")
                        })?;
                    *entry = region;
                }
            }
            Ok(membership)
        }
    }
}

/// Validate the existing clues without attempting a solution.
pub fn validate(grid: &Grid, layout: Option<&Layout>, options: Options) -> Result<Report> {
    let size = usize::from(grid.size);
    if size == 0 || size > 64 {
        return Err(parameter("size must be in 1 through 64").parameter("size"));
    }
    limit(grid.cells.len(), 4096, "grid exceeds 4096 cells")?;
    if grid.cells.len() != size * size {
        return Err(invalid("grid must contain exactly size squared cells"));
    }
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, 4 * MIB, &mut cancelled)?;
    work.charge(grid.cells.len() * 4).map_err(Stop::error)?;
    let membership = layout
        .map(|layout| regions(layout, size, &mut work))
        .transpose()?;
    let mut seen = vec![None; (2 + usize::from(membership.is_some())) * size * size];
    let mut report = Report {
        size,
        status: Status::Complete,
        empty_cells: 0,
        issues: Vec::new(),
    };
    for (index, &value) in grid.cells.iter().enumerate() {
        let at = cell(index, size);
        if value == 0 {
            report.empty_cells += 1;
            continue;
        }
        if !(1..=size as i32).contains(&value) {
            report.issues.push(Issue::OutOfRange { cell: at, value });
            continue;
        }
        let units = [
            Some(at.row),
            Some(size + at.column),
            membership.as_ref().map(|r| 2 * size + r[index]),
        ];
        for (axis, unit) in units.into_iter().enumerate() {
            let Some(unit) = unit else { continue };
            let slot = &mut seen[unit * size + value as usize - 1];
            if let Some(first) = *slot {
                let issue = match axis {
                    0 => Issue::DuplicateRow {
                        cell: at,
                        first,
                        value,
                    },
                    1 => Issue::DuplicateColumn {
                        cell: at,
                        first,
                        value,
                    },
                    _ => Issue::DuplicateRegion {
                        cell: at,
                        first,
                        value,
                    },
                };
                report.issues.push(issue);
            } else {
                *slot = Some(at);
            }
        }
    }
    report.status = if !report.issues.is_empty() {
        Status::Invalid
    } else if report.empty_cells != 0 {
        Status::Partial
    } else {
        Status::Complete
    };
    check_bytes(&report, 8 * MIB)?;
    Ok(report)
}
