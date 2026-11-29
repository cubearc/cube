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
        metadata as m,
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

struct ProfileRow {
    contract: c::Entry,
    metadata: Option<m::Metadata>,
}

macro_rules! facts {
    ($descriptor:expr, $name:literal, $family:literal, $class:ident, $alphabet:literal, $limitation:literal,
     $resource:literal, $rust:literal, $sources:expr $(,)?) => {
        m::Metadata {
            schema_version: 1,
            canonical_name: $name,
            family: $family,
            aliases: &[],
            security: m::Security {
                classification: m::Classification::$class,
                limitations: $limitation,
                private_input: false,
                private_output: false,
                sensitive_parameters: &[],
            },
            profile: m::Profile {
                variant: $descriptor.description,
                alphabet: $alphabet,
                key: "No key.",
                key_advancement: "No keyed state.",
                block_bits: None,
                output_bits: None,
            },
            resources: &[],
            resource_notes: $resource,
            rust_api: $rust,
            python_api: "execute_legacy_profile",
            references: $sources,
        }
    };
}

const CODE_PAGE_REFERENCES: &[&str] = &[
    "https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP437.TXT",
    "https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/EBCDIC/CP037.TXT",
];
const RETRO_REFERENCES: &[&str] = &[
    "https://www.commodore.ca/manuals/c64_programmers_reference/c64-programmers_reference-guide.pdf",
    "https://www.atariarchives.org/dere/",
    "https://mirrors.apple2.org.za/ftp.apple.asimov.net/documentation/misc/A2%20REF%20MAN%20030-0357-B%201982.pdf",
];
const ITA2_REFERENCES: &[&str] = &["https://www.itu.int/rec/T-REC-S.1/en"];
const CARD_REFERENCES: &[&str] =
    &["https://www.ed-thelen.org/comp-hist/IBM029-Field-Eng-Maint-Man-r.pdf"];

const KEYBOARD_REFERENCES: &[&str] = &[
    "https://bitsavers.org/pdf/ibm/pc/ps2/Personal_System_2_Hardware_Interface_Technical_Reference_May88.pdf",
    "https://www.usb.org/sites/default/files/hut1_7.pdf",
];

const INSTRUCTION_REFERENCES: &[&str] = &[
    "https://www.bitsavers.org/components/mosTechnology/6500-50A_MCS6500pgmManJan76.pdf",
    "https://www.nxp.com/products/MC68000",
];

macro_rules! row {
    ($id:literal, $slug:literal, $category:literal, $description:literal, $params:ty, $ins:expr => $outs:expr,
     $input:expr, $output:expr, $items:expr, $work:expr, $memory:expr $(; ($($metadata:tt)*))?) => {{
        let contract = c::Entry {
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
        };
        ProfileRow { contract, metadata: row!(@metadata contract.descriptor $(, ($($metadata)*))?) }
    }};
    (@metadata $descriptor:expr) => { None };
    (@metadata $descriptor:expr, ($($metadata:tt)*)) => { Some(facts!($descriptor, $($metadata)*)) };
}

const ROWS: &[ProfileRow] = &[
    row!("encoding.code_page.encode", "code-page-encode", "encoding",
    "Encode exact Unicode scalars in an explicit CP437 or CP037 code page.", code_page::Options,
    &[port::<String>("input", "text", true)] => &[bytes("output", true)],
    MIB + 1024, 4 * MIB, MIB, 16 * MIB, 8 * MIB; (
        "Encode IBM code pages",
        "historical_text",
        Encoding,
        "Exact Unicode scalars mapped by CP437 or CP037 revision 2.00.",
        "The selected table defines accepted scalars.",
        "1 MiB of input and 4 MiB of output.",
        "cube_core::encoding::code_page::encode",
        CODE_PAGE_REFERENCES,
    )),
    row!("encoding.code_page.decode", "code-page-decode", "encoding",
    "Decode the selected OEM or EBCDIC code page while preserving control scalars.", code_page::Options,
    &[bytes("input", true)] => &[port::<String>("output", "text", true)],
    MIB + 1024, 4 * MIB, MIB, 8 * MIB, 8 * MIB; (
        "Decode IBM code pages",
        "historical_text",
        Encoding,
        "All 256 bytes of the required CP437 or CP037 table.",
        "Control bytes map to their documented scalars.",
        "1 MiB of input and 4 MiB of output.",
        "cube_core::encoding::code_page::decode",
        CODE_PAGE_REFERENCES,
    )),
    row!("symbol.ita2.encode", "ita2-encode", "symbols",
    "Encode international ITA2 text with explicit shift evidence and optional bit packing.", ita2::EncodeOptions,
    &[port::<String>("text", "text", true)] => &[
        port::<Codes>("codes", "json", true), port::<ita2::TapeReport>("report", "json", true),
        bytes("packed", false), port::<u32>("valid_bits", "json", false)
    ], MIB, MIB, 65536, 8 * MIB, 2 * MIB; (
        "Encode ITA2 teleprinter tape",
        "teleprinter",
        Encoding,
        "ITU-T S.1 letters, figures and named controls.",
        "Physical tape requires an explicit packing order.",
        "65,536 code units and 8 Mi work units.",
        "cube_core::encoding::ita2::write_tape",
        ITA2_REFERENCES,
    )),
    row!("symbol.ita2.decode", "ita2-decode", "symbols",
    "Decode international ITA2 code units or packed tape with explicit initial shift.", ita2::DecodeOptions,
    &[port::<Codes>("codes", "json", false), bytes("data", false)] => &[
        port::<Codes>("codes", "json", true), port::<ita2::TapeReport>("report", "json", true)
    ], MIB, MIB, 65536, 8 * MIB, 2 * MIB; (
        "Decode ITA2 teleprinter tape",
        "teleprinter",
        Encoding,
        "Raw five-bit codes and named ITU-T S.1 state.",
        "Packed inputs require a valid-bit count and zero padding.",
        "65,536 code units and 1 MiB of reports.",
        "cube_core::encoding::ita2::read_tape",
        ITA2_REFERENCES,
    )),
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
    4 * MIB, MIB, 65536, 8 * MIB, 8 * MIB; (
        "Encode historical text",
        "historical_text",
        Encoding,
        "Explicit PETSCII, ATASCII or Apple II monitor text.",
        "Plain text is restricted to exact mappings. Tokens retain source bytes and mode evidence.",
        "65,536 bytes or tokens and 8 Mi work units.",
        "cube_core::legacy::retro_text::encode",
        RETRO_REFERENCES,
    )),
    row!("encoding.retro_text.decode", "retro-text-decode", "encoding",
    "Decode PETSCII, ATASCII or Apple II monitor bytes with mode and high-bit evidence.", retro_text::Options,
    &[bytes("input", true)] => &[port::<RetroTokens>("tokens", "json", true), port::<String>("text", "text", false)],
    65536 + 1024, 4 * MIB, 65536, 8 * MIB, 8 * MIB; (
        "Decode historical text",
        "historical_text",
        Encoding,
        "Explicit PETSCII, ATASCII or Apple II monitor text.",
        "Text is returned when it has an exact canonical inverse.",
        "65,536 source bytes or tokens and 4 MiB of reports.",
        "cube_core::legacy::retro_text::decode",
        RETRO_REFERENCES,
    )),
    row!("symbol.punch_card.encode", "punch-card-encode", "symbols",
    "Map IBM 029 or numeric Hollerith cards to exact 12-bit masks.", punch_card::Options,
    &[port::<TextCards>("cards", "json", true)] => &[port::<PunchCards>("cards", "json", true), port::<[u8;12]>("rows", "json", true)],
    8 * MIB, 8 * MIB, 800000, 16 * MIB, 24 * MIB; (
        "Encode IBM 029 punch cards",
        "punched_cards",
        Encoding,
        "Explicit IBM 029 printing or numeric Hollerith assignments.",
        "Padding requires an explicit request for 80 columns.",
        "10,000 cards, 800,000 columns and 8 MiB of output.",
        "cube_core::legacy::punch_card::encode",
        CARD_REFERENCES,
    )),
    row!("symbol.punch_card.decode", "punch-card-decode", "symbols",
    "Validate punched masks and return the canonical card text.", punch_card::Options,
    &[port::<PunchCards>("cards", "json", true)] => &[port::<TextCards>("cards", "json", true), port::<[u8;12]>("rows", "json", true)],
    8 * MIB, 8 * MIB, 800000, 16 * MIB, 24 * MIB; (
        "Decode IBM 029 punch cards",
        "punched_cards",
        Encoding,
        "Twelve-bit masks ordered from row 12 through row 9.",
        "Unassigned patterns fail with their column offset.",
        "10,000 cards, 800,000 columns and 8 MiB of output.",
        "cube_core::legacy::punch_card::decode",
        CARD_REFERENCES,
    )),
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
    MIB, 4 * MIB, 65536, 8 * MIB, 12 * MIB; (
        "Decode PS/2 or HID keyboard codes",
        "keyboard_codes",
        BinaryTransform,
        "Explicit PS/2 Set 2 bytes or USB HID 1.7 page 0x07 usage IDs.",
        "Events carry raw codes and names for review.",
        "65,536 source bytes or usage IDs and 4 MiB of reports.",
        "cube_core::legacy::keyboard::ps2",
        KEYBOARD_REFERENCES,
    )),
    row!("binary.instruction.decode", "instructions", "binary",
    "Disassemble documented NMOS 6502 or original MC68000 instructions as inert records.", instruction::Options,
    &[bytes("input", true)] => &[port::<instruction::Report>("report", "json", true)],
    65536 + 1024, 4 * MIB, 65536, 16 * MIB, 16 * MIB; (
        "Disassemble 6502 or 68000 bytes",
        "instruction_decode",
        BinaryTransform,
        "Documented NMOS 6502 or original MC68000 encodings.",
        "Typed records describe the submitted instruction bytes.",
        "64 KiB of source, 65,536 records, and 4 MiB of reports.",
        "cube_core::legacy::instruction::decode",
        INSTRUCTION_REFERENCES,
    )),
];

const fn contracts<const N: usize>() -> [c::Entry; N] {
    let mut list = [ROWS[0].contract; N];
    let mut index = 0;
    while index < N {
        list[index] = ROWS[index].contract;
        index += 1;
    }
    list
}

pub(crate) const CONTRACTS: &[c::Entry] = &contracts::<{ ROWS.len() }>();

const fn annotations<const N: usize>() -> [m::Entry; N] {
    let mut list = [m::Entry {
        descriptor: CONTRACTS[0].descriptor,
        metadata: None,
    }; N];
    let mut index = 0;
    while index < N {
        list[index] = m::Entry {
            descriptor: CONTRACTS[index].descriptor,
            metadata: ROWS[index].metadata,
        };
        index += 1;
    }
    list
}

pub(crate) const ANNOTATIONS: &[m::Entry] = &annotations::<{ ROWS.len() }>();

const fn descriptors<const N: usize>() -> [Descriptor; N] {
    let mut list = [CONTRACTS[0].descriptor; N];
    let mut index = 0;
    while index < N {
        list[index] = CONTRACTS[index].descriptor;
        index += 1;
    }
    list
}

pub const OPERATIONS: &[Descriptor] = &descriptors::<{ CONTRACTS.len() }>();

pub(crate) fn bound_budget(operation: &str, mut budget: Budget) -> Budget {
    if let Some(profile) = CONTRACTS
        .iter()
        .find(|entry| entry.descriptor.id == operation)
    {
        if let Some(maximum) = profile.limits.max_input_bytes {
            budget.input_bytes = budget.input_bytes.min(maximum as usize);
        }
        if let Some(maximum) = profile.limits.max_output_bytes {
            budget.output_bytes = budget.output_bytes.min(maximum as usize);
        }
    }
    budget
}
