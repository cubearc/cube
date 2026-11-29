//! Count and classify completions of one nonogram line.
use super::{MIB, Result, limit};
use crate::formal_work::{Stop, Work, check_bytes, parameter, resource};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Cell {
    Unknown,
    Empty,
    Filled,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Line {
    #[schemars(length(max = 256))]
    pub cells: Vec<Cell>,
    #[schemars(length(max = 256))]
    pub clues: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[schemars(range(max = 1000))]
    pub enumerate: Option<usize>,
    pub max_work: Option<usize>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Solved,
    NoSolution,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Listing {
    pub lines: Vec<String>,
    pub complete: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub status: Status,
    #[serde(serialize_with = "serialize_count")]
    pub solution_count: u128,
    pub cells: Vec<Cell>,
    pub listing: Option<Listing>,
}

fn serialize_count<S: serde::Serializer>(
    count: &u128,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    if *count <= 9_007_199_254_740_991 {
        serializer.serialize_u64(*count as u64)
    } else {
        serializer.serialize_str(&count.to_string())
    }
}

#[derive(Clone, Copy)]
struct Step {
    end_filled: usize,
    next: usize,
    run: usize,
}

struct Solver<'a> {
    line: &'a Line,
    width: usize,
    empty_prefix: Vec<usize>,
    // None records overflow in a suffix even if that suffix is unreachable.
    counts: Vec<Option<u128>>,
}

impl<'a> Solver<'a> {
    fn new(line: &'a Line) -> Self {
        let width = line.cells.len() + 1;
        let mut empty_prefix = vec![0; width];
        for (at, cell) in line.cells.iter().enumerate() {
            empty_prefix[at + 1] = empty_prefix[at] + usize::from(*cell == Cell::Empty);
        }
        Self {
            line,
            width,
            empty_prefix,
            counts: vec![Some(0); width * (line.clues.len() + 1)],
        }
    }

    fn transitions(&self, at: usize, run: usize) -> [Option<Step>; 2] {
        let skip = self
            .line
            .cells
            .get(at)
            .filter(|&&cell| cell != Cell::Filled)
            .map(|_| Step {
                end_filled: at,
                next: at + 1,
                run,
            });
        let take = self.line.clues.get(run).and_then(|&clue| {
            let end = at + usize::from(clue);
            let gap = usize::from(run + 1 < self.line.clues.len());
            let next = end + gap;
            (next < self.width
                && self.empty_prefix[end] == self.empty_prefix[at]
                && (gap == 0 || self.line.cells[end] != Cell::Filled))
                .then_some(Step {
                    end_filled: end,
                    next,
                    run: run + 1,
                })
        });
        [skip, take]
    }

    fn index(&self, at: usize, run: usize) -> usize {
        run * self.width + at
    }

    fn count(&mut self, work: &mut Work<'_>) -> Result<u128> {
        let terminal = self.index(self.width - 1, self.line.clues.len());
        self.counts[terminal] = Some(1);
        for run in (0..=self.line.clues.len()).rev() {
            for at in (0..self.width - 1).rev() {
                work.charge(3).map_err(Stop::error)?;
                let count = self
                    .transitions(at, run)
                    .into_iter()
                    .flatten()
                    .try_fold(0u128, |count, step| {
                        count.checked_add(self.counts[self.index(step.next, step.run)]?)
                    });
                let index = self.index(at, run);
                self.counts[index] = count;
            }
        }
        self.counts[0].ok_or_else(|| resource("nonogram solution count exceeds u128"))
    }

    fn forced(&self, work: &mut Work<'_>) -> Result<Vec<Cell>> {
        let mut filled_delta = vec![0i32; self.width];
        let mut empty = vec![false; self.width];
        let mut reachable = vec![false; self.counts.len()];
        reachable[0] = true;
        for run in 0..=self.line.clues.len() {
            for at in 0..self.width - 1 {
                work.charge(1).map_err(Stop::error)?;
                if !reachable[self.index(at, run)] {
                    continue;
                }
                for step in self.transitions(at, run).into_iter().flatten() {
                    let dest = self.index(step.next, step.run);
                    if self.counts[dest] == Some(0) {
                        continue;
                    }
                    reachable[dest] = true;
                    filled_delta[at] += 1;
                    filled_delta[step.end_filled] -= 1;
                    if step.end_filled < step.next {
                        empty[step.end_filled] = true;
                    }
                }
            }
        }
        let mut filled = 0;
        Ok((0..self.width - 1)
            .map(|i| {
                filled += filled_delta[i];
                match (filled > 0, empty[i]) {
                    (true, true) => Cell::Unknown,
                    (true, false) => Cell::Filled,
                    _ => Cell::Empty,
                }
            })
            .collect())
    }

    fn list(
        &self,
        at: usize,
        run: usize,
        path: &mut Vec<u8>,
        listing: &mut Listing,
        cap: usize,
        work: &mut Work<'_>,
    ) -> Result<()> {
        work.charge(1).map_err(Stop::error)?;
        if listing.lines.len() == cap {
            return Ok(());
        }
        if path.len() + 1 == self.width {
            work.charge(path.len()).map_err(Stop::error)?;
            listing
                .lines
                .push(String::from_utf8(path.clone()).expect("generated ASCII line"));
            return Ok(());
        }
        for step in self.transitions(at, run).into_iter().flatten() {
            if self.counts[self.index(step.next, step.run)] == Some(0) {
                continue;
            }
            path.resize(step.end_filled, b'#');
            path.resize(step.next, b'.');
            self.list(step.next, step.run, path, listing, cap, work)?;
            path.truncate(at);
        }
        Ok(())
    }
}

/// Count all completions, identify forced cells, and optionally list a bounded prefix.
pub fn solve(line: &Line, options: Options) -> Result<Report> {
    limit(line.cells.len(), 256, "nonogram line exceeds 256 cells")?;
    limit(line.clues.len(), 256, "nonogram exceeds 256 clues")?;
    if line.clues.iter().any(|&n| n == 0 || n > 256) {
        return Err(parameter("each clue must be in 1 through 256").parameter("clues"));
    }
    if options.enumerate.is_some_and(|n| n > 1000) {
        return Err(parameter("listing limit exceeds 1000").parameter("enumerate"));
    }
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, MIB, &mut cancelled)?;
    let mut solver = Solver::new(line);
    let solution_count = solver.count(&mut work)?;
    let mut listing = options.enumerate.map(|n| Listing {
        lines: Vec::new(),
        complete: solution_count <= n as u128,
    });
    if solution_count == 0 {
        return Ok(Report {
            status: Status::NoSolution,
            solution_count,
            cells: Vec::new(),
            listing,
        });
    }
    let cells = solver.forced(&mut work)?;
    if let (Some(listing), Some(cap)) = (&mut listing, options.enumerate) {
        solver.list(0, 0, &mut Vec::new(), listing, cap, &mut work)?;
    }
    let report = Report {
        status: Status::Solved,
        solution_count,
        cells,
        listing,
    };
    check_bytes(&report, 8 * MIB)?;
    Ok(report)
}
