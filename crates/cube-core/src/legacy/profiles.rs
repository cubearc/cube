//! Module-owned legacy operation contracts.
use crate::{
    encoding::{code_page, ita2},
    errors::OperationError,
    legacy::{
        apple_dos, atari_basic, d64, disk_geometry, dos, escp, fat, instruction, keyboard, layout,
        linked_basic, load, punch_card, retro_text, tos,
    },
    operations::{
        Descriptor,
        contracts::{self as c, values},
        execution::Budget,
    },
};
use schemars::JsonSchema;
use serde_json::Value;
use std::sync::OnceLock;

const MIB: u64 = 1 << 20;
pub const MAX_DOCUMENT: usize = 48 << 20;

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct Codes(#[schemars(length(max = 65536))] pub Vec<u8>);

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct RetroTokens(#[schemars(length(max = 65536))] pub Vec<retro_text::Token>);

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct TextCards(#[schemars(length(max = 10000))] pub Vec<String>);

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct PunchCards(#[schemars(length(max = 10000))] pub Vec<Vec<u16>>);

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct BasicLines(#[schemars(length(max = 10000))] pub Vec<linked_basic::RawLine>);

#[derive(JsonSchema, serde::Deserialize)]
#[serde(transparent)]
pub(crate) struct Usages(#[schemars(length(max = 65536))] pub Vec<u16>);

const fn port<T: JsonSchema>(name: &'static str, kind: &'static str, required: bool) -> c::Port {
    c::Port {
        name,
        semantic_type: kind,
        schema: c::schema::<T>,
        required,
    }
}

const fn bytes(name: &'static str, required: bool) -> c::Port {
    port::<values::Bytes>(name, "bytes", required)
}

fn fixture(id: &'static str) -> Result<c::Fixture, OperationError> {
    static FIXTURES: OnceLock<Value> = OnceLock::new();
    let catalog = FIXTURES.get_or_init(|| {
        serde_json::from_str(include_str!("fixtures.json")).expect("reviewed legacy fixtures")
    });
    let row = &catalog[id];
    assert!(row.is_object(), "missing reviewed legacy example for {id}");
    Ok(c::Fixture {
        inputs: row["inputs"].clone(),
        parameters: row["parameters"].clone(),
        outputs: row["outputs"].clone(),
    })
}

macro_rules! row {
    ($id:literal, $slug:literal, $category:literal, $description:literal, $params:ty, $ins:expr => $outs:expr,
     $input:expr, $output:expr, $items:expr, $work:expr, $memory:expr) => {
        c::Entry {
            operation_version: 1,
            descriptor: Descriptor {
                id: $id,
                category: $category,
                description: $description,
                input_type: "json",
                output_type: "json",
                parameters: &[],
                deterministic: true,
                reversible: None,
                command: concat!("legacy profile ", $slug),
                example: concat!("cube legacy profile ", $slug, " --input request.json"),
            },
            inputs: $ins,
            outputs: $outs,
            parameters: c::schema::<$params>,
            limits: c::Limits {
                max_input_bytes: Some($input),
                max_output_bytes: Some($output),
                max_items: Some($items),
                max_work: Some($work),
                max_memory_bytes: Some($memory),
            },
            fixture: || fixture($id),
        }
    };
}

pub(crate) const ROWS: &[c::Entry] = &[
    row!("encoding.code_page.encode", "code-page-encode", "encoding",
        "Encode exact Unicode scalars in an explicit CP437 or CP037 code page.", code_page::Options,
        &[port::<String>("input", "text", true)] => &[bytes("output", true)],
        MIB + 1024, 4 * MIB, MIB, 16 * MIB, 8 * MIB),
    row!("encoding.code_page.decode", "code-page-decode", "encoding",
        "Decode the selected OEM or EBCDIC code page while preserving control scalars.", code_page::Options,
        &[bytes("input", true)] => &[port::<String>("output", "text", true)],
        MIB + 1024, 4 * MIB, MIB, 8 * MIB, 8 * MIB),
    row!("symbol.ita2.encode", "ita2-encode", "symbols",
        "Encode international ITA2 text with explicit shift evidence and optional bit packing.", ita2::EncodeOptions,
        &[port::<String>("text", "text", true)] => &[
            port::<Codes>("codes", "json", true), port::<ita2::TapeReport>("report", "json", true),
            bytes("packed", false), port::<u32>("valid_bits", "json", false)
        ], MIB, MIB, 65536, 8 * MIB, 2 * MIB),
    row!("symbol.ita2.decode", "ita2-decode", "symbols",
        "Decode international ITA2 code units or packed tape with explicit initial shift.", ita2::DecodeOptions,
        &[port::<Codes>("codes", "json", false), bytes("data", false)] => &[
            port::<Codes>("codes", "json", true), port::<ita2::TapeReport>("report", "json", true)
        ], MIB, MIB, 65536, 8 * MIB, 2 * MIB),
    row!("file.load_segments.inspect", "load-segments", "file",
        "Inspect C64 PRG or Atari XEX addresses, vector fragments and overlaps.", load::Options,
        &[bytes("input", true)] => &[port::<load::Report>("report", "json", true), bytes("payload", false)],
        MIB + 1024, MIB, 4096, 8 * MIB, 4 * MIB),
    row!("file.atr.inspect", "atr", "file",
        "Inspect Atari ATR geometry and select an exact one-based logical sector.", disk_geometry::AtrOptions,
        &[bytes("input", true)] => &[port::<disk_geometry::Atr>("report", "json", true), bytes("sector", false)],
        16 * MIB + 1024, MIB, 65536, 32 * MIB, 24 * MIB),
    row!("file.dos_layout.inspect", "dos-layout", "file",
        "Inspect DOS COM ranges or MZ headers, relocations and secondary PE signatures.", dos::Options,
        &[bytes("input", true)] => &[port::<dos::Report>("report", "json", true)],
        16 * MIB + 1024, MIB, 65536, 32 * MIB, 24 * MIB),
    row!("file.tos_prg.inspect", "tos-prg", "file",
        "Inspect Atari GEMDOS executable segments, DRI symbols and relocation offsets.", layout::Empty,
        &[bytes("input", true)] => &[port::<tos::Report>("report", "json", true)],
        16 * MIB + 1024, 4 * MIB, 65536, 32 * MIB, 32 * MIB),
    row!("file.atari_st.inspect", "atari-st", "file",
        "Validate an explicit raw Atari ST disk geometry against its boot sector.", disk_geometry::StOptions,
        &[bytes("input", true)] => &[port::<disk_geometry::St>("report", "json", true), bytes("sector", false)],
        32 * MIB + 1024, 4 * MIB, 65535, 64 * MIB, 48 * MIB),
    row!("encoding.retro_text.encode", "retro-text-encode", "encoding",
        "Encode an explicit historical text subset or validated lossless tokens.", retro_text::Options,
        &[port::<String>("text", "text", false), port::<RetroTokens>("tokens", "json", false)] => &[bytes("output", true)],
        4 * MIB, MIB, 65536, 8 * MIB, 8 * MIB),
    row!("encoding.retro_text.decode", "retro-text-decode", "encoding",
        "Decode PETSCII, ATASCII or Apple II monitor bytes with mode and high-bit evidence.", retro_text::Options,
        &[bytes("input", true)] => &[port::<RetroTokens>("tokens", "json", true), port::<String>("text", "text", false)],
        65536 + 1024, 4 * MIB, 65536, 8 * MIB, 8 * MIB),
    row!("symbol.punch_card.encode", "punch-card-encode", "symbols",
        "Map IBM 029 or numeric Hollerith cards to exact 12-bit masks.", punch_card::Options,
        &[port::<TextCards>("cards", "json", true)] => &[port::<PunchCards>("cards", "json", true), port::<[u8;12]>("rows", "json", true)],
        8 * MIB, 8 * MIB, 800000, 16 * MIB, 24 * MIB),
    row!("symbol.punch_card.decode", "punch-card-decode", "symbols",
        "Validate punched masks and return the canonical card text.", punch_card::Options,
        &[port::<PunchCards>("cards", "json", true)] => &[port::<TextCards>("cards", "json", true), port::<[u8;12]>("rows", "json", true)],
        8 * MIB, 8 * MIB, 800000, 16 * MIB, 24 * MIB),
    row!("file.escp.inspect", "escp", "file",
        "Inspect a bounded 24-pin Epson ESC/P 2 subset with exact command and payload spans.", escp::Options,
        &[bytes("input", true)] => &[port::<escp::Report>("report", "json", true)],
        MIB + 1024, 4 * MIB, 65536, 8 * MIB, 16 * MIB),
    row!("file.fat.inspect", "fat", "file",
        "Inspect FAT12 or FAT16 short entries and extract a selected file at an explicit partition offset.", fat::Options,
        &[bytes("input", true)] => &[port::<fat::Report>("report", "json", true), bytes("file", false)],
        32 * MIB + 1024, 20 * MIB, 65536, 64 * MIB, 80 * MIB),
    row!("file.d64.inspect", "d64", "file",
        "Inspect Commodore 1541 BAM, directory and PRG or SEQ sector chains.", d64::Options,
        &[bytes("input", true)] => &[port::<d64::Report>("report", "json", true), bytes("file", false)],
        201 * 1024, MIB, 683, 4 * MIB, 4 * MIB),
    row!("file.apple_dos.inspect", "apple-dos", "file",
        "Inspect DOS 3.3 catalog and return selected file sectors in explicit Apple II sector order.", apple_dos::Options,
        &[bytes("input", true)] => &[port::<apple_dos::Report>("report", "json", true), bytes("file", false)],
        144384, MIB, 560, 4 * MIB, 4 * MIB),
    row!("file.linked_basic.encode", "linked-basic-encode", "file",
        "Encode Commodore BASIC V2 or Applesoft as a linked program at an explicit origin.", linked_basic::Options,
        &[port::<String>("text", "text", false), port::<BasicLines>("lines", "json", false)] => &[bytes("output", true)],
        MIB, MIB, 10000, 8 * MIB, 8 * MIB),
    row!("file.linked_basic.decode", "linked-basic-decode", "file",
        "Parse a Commodore BASIC V2 or Applesoft program into exact line records and a listing.", linked_basic::Options,
        &[bytes("input", true)] => &[port::<linked_basic::Report>("report", "json", true)],
        65536 + 1024, 8 * MIB, 10000, 8 * MIB, 16 * MIB),
    row!("file.atari_basic.inspect", "atari-basic", "file",
        "Inspect explicit Atari BASIC Revision B or C saved variable and statement tables.", atari_basic::Options,
        &[bytes("input", true)] => &[port::<atari_basic::Report>("report", "json", true)],
        65536 + 1024, MIB, 10000, 8 * MIB, 8 * MIB),
    row!("symbol.keyboard.decode", "keyboard", "symbols",
        "Decode PS/2 Set 2 transitions or map USB HID 1.7 Keyboard/Keypad usages.", keyboard::Options,
        &[bytes("data", false), port::<Usages>("usages", "json", false)] => &[port::<keyboard::Report>("report", "json", true)],
        MIB, 4 * MIB, 65536, 8 * MIB, 12 * MIB),
    row!("binary.instruction.decode", "instructions", "binary",
        "Disassemble documented NMOS 6502 or original MC68000 instructions as inert records.", instruction::Options,
        &[bytes("input", true)] => &[port::<instruction::Report>("report", "json", true)],
        65536 + 1024, 4 * MIB, 65536, 16 * MIB, 16 * MIB),
];

const fn descriptors<const N: usize>() -> [Descriptor; N] {
    let mut list = [ROWS[0].descriptor; N];
    let mut index = 0;
    while index < N {
        list[index] = ROWS[index].descriptor;
        index += 1;
    }
    list
}

pub const OPERATIONS: &[Descriptor] = &descriptors::<{ ROWS.len() }>();

pub(crate) fn bound_budget(operation: &str, mut budget: Budget) -> Budget {
    if let Some(profile) = ROWS.iter().find(|entry| entry.descriptor.id == operation) {
        if let Some(maximum) = profile.limits.max_input_bytes {
            budget.input_bytes = budget.input_bytes.min(maximum as usize);
        }
        if let Some(maximum) = profile.limits.max_output_bytes {
            budget.output_bytes = budget.output_bytes.min(maximum as usize);
        }
    }
    budget
}
