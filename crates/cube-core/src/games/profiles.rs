//! Canonical contracts for bounded game data.
use super::{MIB, Options, cards, chess, grids, nonogram, pgn};
use crate::{
    errors::OperationError,
    operations::{
        Descriptor,
        contracts::{self as c},
        execution::Budget,
        metadata as m,
    },
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::sync::OnceLock;

/// JSON envelope capacity including the largest admitted structured record.
pub const MAX_DOCUMENT: usize = 9 << 20;
/// Hard compact report budget for game operations with structured outputs.
pub const MAX_OUTPUT: usize = 8 << 20;

#[derive(Deserialize, JsonSchema)]
#[serde(transparent)]
pub(crate) struct Moves(#[schemars(length(max = 4096))] pub Vec<String>);

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SudokuOptions {
    #[serde(default)]
    pub layout: grids::Layout,
    pub max_work: Option<usize>,
}

const fn text(name: &'static str) -> c::Port {
    port::<String>(name, "text")
}
const fn record<T: JsonSchema>(name: &'static str) -> c::Port {
    port::<T>(name, "json")
}
const fn port<T: JsonSchema>(name: &'static str, semantic_type: &'static str) -> c::Port {
    c::Port {
        name,
        semantic_type,
        schema: c::schema::<T>,
        required: true,
    }
}

fn fixture(id: &'static str) -> Result<c::Fixture, OperationError> {
    static FIXTURES: OnceLock<Value> = OnceLock::new();
    let catalog = FIXTURES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures.json")).expect("reviewed game fixtures")
    });
    let row = &catalog[id];
    assert!(row.is_object(), "missing reviewed game fixture for {id}");
    Ok(c::Fixture {
        inputs: row["inputs"].clone(),
        parameters: row["parameters"].clone(),
        outputs: row["outputs"].clone(),
    })
}

struct Row {
    contract: c::Entry,
    metadata: m::Metadata,
}

macro_rules! row {
    ($id:literal, $slug:literal, $title:literal, $description:literal, $options:ty,
     $inputs:expr => $outputs:expr, $input:expr, $output:expr, $items:expr, $work:expr, $memory:expr,
     $private:literal, $sources:expr) => {{
        let descriptor = Descriptor {
            id: $id,
            category: "games",
            description: $description,
            input_type: "json",
            output_type: "json",
            parameters: &[],
            deterministic: true,
            reversible: None,
            command: concat!("game profile ", $slug),
            example: concat!("cube game profile ", $slug, " --input request.json"),
        };
        Row {
            contract: c::Entry {
                operation_version: 1,
                descriptor,
                inputs: $inputs,
                outputs: $outputs,
                parameters: c::schema::<$options>,
                limits: c::Limits {
                    max_input_bytes: Some($input as u64),
                    max_output_bytes: Some($output as u64),
                    max_items: Some($items),
                    max_work: Some($work as u64),
                    max_memory_bytes: Some($memory as u64),
                },
                fixture: || fixture($id),
            },
            metadata: m::Metadata {
                schema_version: 1,
                canonical_name: $title,
                family: "games",
                aliases: &[],
                security: m::Security {
                    classification: m::Classification::PuzzleCode,
                    private_input: $private,
                    private_output: $private,
                    sensitive_parameters: &[],
                    limitations: "Runs on explicit caller data in memory.",
                },
                profile: m::Profile {
                    variant: $description,
                    alphabet: "Uses the selected game notation or data model.",
                    key: "No key.",
                    key_advancement: "No keyed state.",
                    block_bits: None,
                    output_bits: None,
                },
                resources: &[],
                resource_notes: "The operation contract specifies per-profile limits.",
                rust_api: "cube_core::games",
                python_api: "execute_game_profile",
                references: $sources,
            },
        }
    }};
}

const PGN: &str = "https://www.saremba.de/chessgml/standards/pgn/pgn-complete.htm";
const MOVEGEN: &str =
    "https://github.com/analog-hors/cozy-chess/tree/1d8a04d1510071931132ce11e988ced0d41807c8";
const LATIN: &str = "https://arxiv.org/abs/0903.5142v1";
const SUDOKU: &str =
    "https://gp.worldpuzzle.org/sites/default/files/Puzzles/2015/2015_SudokuRound1_IB_v2.pdf";
const NONOGRAM: &str = "https://web.mat.upc.edu/victor.franco.sanchez/nonograms/";
const FISHER_YATES: &str = "https://xlinux.nist.gov/dads/HTML/fisherYatesShuffle.html";
const FARO: &str = "https://pages.uoregon.edu/kantor/PAPERS/PerfectShuffles.pdf";
const ROWS: &[Row] = &[
    row!("game.chess.fen.parse", "fen-parse", "Parse FEN",
        "Parse six-field FEN and report local validity.", Options, &[text("input")] => &[record::<chess::Position>("report")],
        8192, MIB, 1, 65536, MIB, false, &[PGN]),
    row!("game.chess.fen.format", "fen-format", "Format FEN",
        "Format an expanded standard chess position as canonical FEN.", Options, &[record::<chess::Fen>("position")] => &[record::<chess::Position>("report")],
        8192, MIB, 1, 65536, MIB, false, &[PGN]),
    row!("game.chess.moves", "chess-moves", "List legal chess moves",
        "List sorted legal UCI moves and check, checkmate or stalemate.", Options, &[text("fen")] => &[record::<chess::LegalReport>("report")],
        MIB, MIB, 256, MIB, 16*MIB, false, &[PGN, MOVEGEN]),
    row!("game.chess.apply", "chess-apply", "Apply chess moves",
        "Apply explicit legal UCI moves and report the final standard position.", Options, &[text("fen"), record::<Moves>("moves")] => &[record::<chess::LegalReport>("report")],
        MIB, MIB, 4096, MIB, 16*MIB, false, &[PGN, MOVEGEN]),
    row!("game.chess.pgn.parse", "pgn-parse", "Parse PGN",
        "Parse PGN tags and variations with source spans and optional legal replay.", pgn::Options, &[text("input")] => &[record::<pgn::Report>("report")],
        MIB+4096, 8*MIB, 65536, 16*MIB, 32*MIB, true, &[PGN, MOVEGEN]),
    row!("game.chess.pgn.format", "pgn-format", "Format PGN",
        "Serialize the bounded PGN subset with explicit ordered tags and variations.", pgn::Options, &[record::<pgn::Report>("record")] => &[text("output")],
        8*MIB+4096, MIB, 65536, 16*MIB, 32*MIB, true, &[PGN]),
    row!("game.latin.validate", "latin-square", "Validate a Latin square",
        "Check Latin square clues and report ordered duplicate and range evidence.", Options, &[record::<grids::Grid>("grid")] => &[record::<grids::Report>("report")],
        MIB, 8*MIB, 4096, 4*MIB, 16*MIB, false, &[LATIN]),
    row!("game.sudoku.validate", "sudoku", "Validate Sudoku",
        "Validate rows, columns and the selected Sudoku region partition.", SudokuOptions, &[record::<grids::Grid>("grid")] => &[record::<grids::Report>("report")],
        MIB, 8*MIB, 4096, 4*MIB, 16*MIB, false, &[SUDOKU]),
    row!("game.nonogram.line", "nonogram-line", "Solve a nonogram line",
        "Count exact nonogram line completions and identify forced cells.", nonogram::Options, &[record::<nonogram::Line>("line")] => &[record::<nonogram::Report>("report")],
        MIB, 8*MIB, 256, MIB, 16*MIB, false, &[NONOGRAM]),
    row!("game.cards.shuffle", "shuffle-cards", "Shuffle a deck",
        "Apply an exact permutation or shuffle a deck with explicit words or state.", Options, &[record::<cards::Deck>("deck"), record::<cards::Method>("method")] => &[record::<cards::Report>("report")],
        MIB, MIB, 65536, MIB, 16*MIB, false, &[FISHER_YATES, FARO]),
];

const fn contracts<const N: usize>() -> [c::Entry; N] {
    let mut list = [ROWS[0].contract; N];
    let mut i = 0;
    while i < N {
        list[i] = ROWS[i].contract;
        i += 1;
    }
    list
}
const fn metadata<const N: usize>() -> [m::Entry; N] {
    let mut list = [m::Entry {
        descriptor: ROWS[0].contract.descriptor,
        metadata: None,
    }; N];
    let mut i = 0;
    while i < N {
        list[i] = m::Entry {
            descriptor: ROWS[i].contract.descriptor,
            metadata: Some(ROWS[i].metadata),
        };
        i += 1;
    }
    list
}
const fn descriptors<const N: usize>() -> [Descriptor; N] {
    let mut list = [ROWS[0].contract.descriptor; N];
    let mut i = 0;
    while i < N {
        list[i] = ROWS[i].contract.descriptor;
        i += 1;
    }
    list
}

pub(crate) const CONTRACTS: &[c::Entry] = &contracts::<{ ROWS.len() }>();
pub(crate) const ANNOTATIONS: &[m::Entry] = &metadata::<{ ROWS.len() }>();
/// Exact module-owned catalog used by the public transports.
pub const OPERATIONS: &[Descriptor] = &descriptors::<{ ROWS.len() }>();

pub(crate) fn bound_budget(operation: &str, mut budget: Budget) -> Budget {
    if let Some(row) = CONTRACTS.iter().find(|row| row.descriptor.id == operation) {
        budget.input_bytes = budget
            .input_bytes
            .min(row.limits.max_input_bytes.unwrap_or(MIB as u64) as usize);
        budget.output_bytes = budget
            .output_bytes
            .min(row.limits.max_output_bytes.unwrap_or(MIB as u64) as usize);
    }
    budget
}
