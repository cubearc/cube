//! Linked program images for Commodore BASIC V2 and Applesoft BASIC.
use super::layout::{Span, bound, invalid, le16, resource, slice};
use crate::{
    encoding,
    errors::{ErrorCode, OperationError},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const MAX_SOURCE: usize = 1 << 16;
const MAX_LINES: usize = 10000;
const C64: &str = "END|FOR|NEXT|DATA|INPUT#|INPUT|DIM|READ|LET|GOTO|RUN|IF|RESTORE|GOSUB|RETURN|REM|STOP|ON|WAIT|LOAD|SAVE|VERIFY|DEF|POKE|PRINT#|PRINT|CONT|LIST|CLR|CMD|SYS|OPEN|CLOSE|GET|NEW|TAB(|TO|FN|SPC(|THEN|NOT|STEP|+|-|*|/|^|AND|OR|>|=|<|SGN|INT|ABS|USR|FRE|POS|SQR|RND|LOG|EXP|COS|SIN|TAN|ATN|PEEK|LEN|STR$|VAL|ASC|CHR$|LEFT$|RIGHT$|MID$|GO";
const APPLE: &str = "END|FOR|NEXT|DATA|INPUT|DEL|DIM|READ|GR|TEXT|PR#|IN#|CALL|PLOT|HLIN|VLIN|HGR2|HGR|HCOLOR=|HPLOT|DRAW|XDRAW|HTAB|HOME|ROT=|SCALE=|SHLOAD|TRACE|NOTRACE|NORMAL|INVERSE|FLASH|COLOR=|POP|VTAB|HIMEM:|LOMEM:|ONERR|RESUME|RECALL|STORE|SPEED=|LET|GOTO|RUN|IF|RESTORE|&|GOSUB|RETURN|REM|STOP|ON|WAIT|LOAD|SAVE|DEF|POKE|PRINT|CONT|LIST|CLEAR|GET|NEW|TAB(|TO|FN|SPC(|THEN|AT|NOT|STEP|+|-|*|/|^|AND|OR|>|=|<|SGN|INT|ABS|USR|FRE|SCRN(|PDL|POS|SQR|RND|LOG|EXP|COS|SIN|TAN|ATN|PEEK|LEN|STR$|VAL|ASC|CHR$|LEFT$|RIGHT$|MID$";

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    CommodoreV2,
    Applesoft,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
    pub load_address: Option<u16>,
    #[serde(default)]
    pub prg_wrapper: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLine {
    pub number: u16,
    pub raw_hex: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Text,
    Quote,
    Rem,
    Data,
    Keyword,
}

#[derive(Serialize, JsonSchema)]
pub struct Lexeme {
    pub kind: Kind,
    pub source: Span,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<&'static str>,
}

#[derive(Serialize, JsonSchema)]
pub struct Line {
    pub number: u16,
    pub source: Span,
    pub next_address: u16,
    pub raw_hex: String,
    pub lexemes: Vec<Lexeme>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: Profile,
    pub load_address: u16,
    pub prg_wrapper: bool,
    pub listing: String,
    pub listing_exact: bool,
    pub lines: Vec<Line>,
}

impl Options {
    fn base(&self) -> Result<u16, OperationError> {
        let invalid = |msg| OperationError::new(ErrorCode::InvalidParameter, msg);
        if self.prg_wrapper && self.profile != Profile::CommodoreV2 {
            return Err(invalid("the PRG wrapper requires Commodore BASIC V2"));
        }
        match (self.profile, self.load_address) {
            (_, Some(0)) => Err(invalid("load address must be nonzero")),
            (_, Some(base)) => Ok(base),
            (Profile::CommodoreV2, None) => Ok(0x0801),
            (Profile::Applesoft, None) => {
                Err(invalid("Applesoft requires an explicit load address"))
            }
        }
    }

    fn table(&self) -> Vec<&'static str> {
        match self.profile {
            Profile::CommodoreV2 => C64,
            Profile::Applesoft => APPLE,
        }
        .split('|')
        .collect()
    }
}

#[derive(Clone, Copy, Default)]
enum State {
    #[default]
    Code,
    Quote,
    Rem,
    Data {
        quoted: bool,
    },
}

impl State {
    fn keyword(&mut self, name: &str) {
        match name {
            "REM" => *self = Self::Rem,
            "DATA" => *self = Self::Data { quoted: false },
            _ => {}
        }
    }

    fn literal(&mut self, byte: u8) -> Kind {
        match *self {
            Self::Code if byte == b'"' => {
                *self = Self::Quote;
                Kind::Quote
            }
            Self::Code => Kind::Text,
            Self::Quote => {
                if byte == b'"' {
                    *self = Self::Code;
                }
                Kind::Quote
            }
            Self::Rem => Kind::Rem,
            Self::Data { quoted } => {
                if byte == b'"' {
                    *self = Self::Data { quoted: !quoted };
                }
                if byte == b':' && !quoted {
                    *self = Self::Code;
                }
                Kind::Data
            }
        }
    }
}

fn raw_keyword(
    byte: u8,
    table: &[&'static str],
    profile: Profile,
    offset: usize,
) -> Result<&'static str, OperationError> {
    if byte == 255 && profile == Profile::CommodoreV2 {
        return Ok("π");
    }
    table
        .get(usize::from(byte - 128))
        .copied()
        .ok_or_else(|| invalid(offset, "unknown BASIC token"))
}

fn lex(
    body: &[u8],
    start: usize,
    table: &[&'static str],
    profile: Profile,
    listing: &mut String,
) -> Result<(Vec<Lexeme>, bool), OperationError> {
    use std::fmt::Write;
    let mut state = State::default();
    let mut lexemes: Vec<Lexeme> = Vec::new();
    let mut exact = true;
    for (i, &byte) in body.iter().enumerate() {
        let (kind, keyword) = if matches!(state, State::Code) && byte >= 128 {
            let name = raw_keyword(byte, table, profile, start + i)?;
            state.keyword(name);
            listing.push_str(name);
            (Kind::Keyword, Some(name))
        } else {
            let kind = state.literal(byte);
            if !(32..127).contains(&byte) {
                write!(listing, "\\x{byte:02X}").expect("string write");
                exact = false;
            } else {
                listing.push(char::from(byte));
            }
            (kind, None)
        };
        if let Some(last) = lexemes
            .last_mut()
            .filter(|last| last.kind == kind && keyword.is_none())
        {
            last.source.length += 1;
        } else {
            lexemes.push(Lexeme {
                kind,
                source: Span::new(start + i, 1),
                keyword,
            });
        }
    }
    Ok((lexemes, exact))
}

fn address_extent(base: u16, length: usize, offset: usize) -> Result<(), OperationError> {
    if usize::from(base) + length > 65536 {
        return Err(invalid(
            offset,
            "linked BASIC image wraps its 16-bit address range",
        ));
    }
    Ok(())
}

/// Parse a linked BASIC program and preserve exact bytes, state and next-line addresses.
pub fn decode(data: &[u8], options: Options) -> Result<Report, OperationError> {
    use std::fmt::Write;
    bound(data, MAX_SOURCE)?;
    let minimum = options.base()?;
    let prefix = usize::from(options.prg_wrapper) * 2;
    let base = if options.prg_wrapper {
        let base = le16(data, 0)?;
        if base == 0
            || options
                .load_address
                .is_some_and(|requested| requested != base)
        {
            return Err(invalid(
                0,
                "PRG wrapper load address differs from supplied address",
            ));
        }
        base
    } else {
        minimum
    };
    address_extent(base, data.len() - prefix, prefix)?;
    let table = options.table();
    let mut lines = Vec::new();
    let mut listing = String::new();
    let mut listing_exact = true;
    let mut previous = None;
    let mut offset = prefix;
    loop {
        let next = le16(data, offset)?;
        if next == 0 {
            if offset + 2 != data.len() {
                return Err(invalid(offset + 2, "bytes after BASIC end marker"));
            }
            break;
        }
        if lines.len() == MAX_LINES {
            return Err(resource("BASIC program exceeds 10000 lines"));
        }
        let number = le16(data, offset + 2)?;
        if number > 63999 || previous.is_some_and(|n| number <= n) {
            return Err(invalid(
                offset + 2,
                "BASIC line number is out of range or order",
            ));
        }
        let end = usize::from(
            next.checked_sub(base)
                .ok_or_else(|| invalid(offset, "BASIC link precedes load address"))?,
        ) + prefix;
        if end < offset + 5 || end > data.len().saturating_sub(2) {
            return Err(invalid(
                offset,
                "BASIC link does not point to a complete following record",
            ));
        }
        let body = slice(data, offset + 4, end - offset - 5)?;
        if body.contains(&0) || data[end - 1] != 0 {
            return Err(invalid(
                end - 1,
                "BASIC line terminator disagrees with its link",
            ));
        }
        write!(&mut listing, "{number} ").expect("string write");
        let body_start = listing.len();
        let (lexemes, exact) = lex(body, offset + 4, &table, options.profile, &mut listing)?;
        if exact && listing_exact {
            let mut work = 8 << 20;
            listing_exact = tokenize(
                &listing[body_start..],
                &table,
                options.profile,
                offset + 4,
                &mut work,
            )
            .is_ok_and(|candidate| candidate == body);
        } else {
            listing_exact = false;
        }
        listing.push('\n');
        if listing.len() > 1 << 20 {
            return Err(resource("BASIC listing exceeds 1 MiB"));
        }
        lines.push(Line {
            number,
            source: Span::new(offset, end - offset),
            next_address: next,
            raw_hex: encoding::hex_encode(body),
            lexemes,
        });
        previous = Some(number);
        offset = end;
    }
    Ok(Report {
        profile: options.profile,
        load_address: base,
        prg_wrapper: options.prg_wrapper,
        listing,
        listing_exact,
        lines,
    })
}

fn tokenize(
    source: &str,
    table: &[&str],
    profile: Profile,
    offset: usize,
    work: &mut usize,
) -> Result<Vec<u8>, OperationError> {
    let mut output = Vec::new();
    let mut state = State::default();
    let mut index = 0;
    while index < source.len() {
        let bytes = &source.as_bytes()[index..];
        let byte = bytes[0];
        if matches!(state, State::Code) {
            if profile == Profile::Applesoft && byte == b' ' {
                index += 1;
                continue;
            }
            if profile == Profile::CommodoreV2 && bytes.starts_with("π".as_bytes()) {
                output.push(255);
                index += "π".len();
                continue;
            }
            if byte == b'?' {
                let code = table
                    .iter()
                    .position(|&name| name == "PRINT")
                    .expect("PRINT token");
                output.push(128 + code as u8);
                index += 1;
                continue;
            }
            *work = work
                .checked_sub(table.len())
                .ok_or_else(|| resource("BASIC tokenization exceeds 8 Mi work units"))?;
            let selected = table
                .iter()
                .enumerate()
                .filter(|(_, name)| {
                    bytes
                        .get(..name.len())
                        .is_some_and(|start| start.eq_ignore_ascii_case(name.as_bytes()))
                })
                .max_by_key(|(_, name)| name.len());
            if let Some((code, name)) = selected {
                output.push(128 + code as u8);
                index += name.len();
                state.keyword(name);
                continue;
            }
        }
        if !(32..127).contains(&byte) {
            return Err(invalid(
                offset + index,
                "text contains unsupported BASIC source bytes",
            ));
        }
        let literal = if matches!(state, State::Code) {
            byte.to_ascii_uppercase()
        } else {
            byte
        };
        state.literal(literal);
        output.push(literal);
        index += 1;
    }
    Ok(output)
}

struct Writer {
    options: Options,
    base: u16,
    table: Vec<&'static str>,
    prefix: usize,
    output: Vec<u8>,
    previous: Option<u16>,
    lines: usize,
}

impl Writer {
    fn new(options: Options) -> Result<Self, OperationError> {
        let base = options.base()?;
        address_extent(base, 2, 0)?;
        let table = options.table();
        let output = if options.prg_wrapper {
            base.to_le_bytes().to_vec()
        } else {
            Vec::new()
        };
        Ok(Self {
            options,
            base,
            table,
            prefix: output.len(),
            output,
            previous: None,
            lines: 0,
        })
    }

    fn push(&mut self, number: u16, code: &[u8], offset: usize) -> Result<(), OperationError> {
        if self.lines == MAX_LINES {
            return Err(resource("BASIC program exceeds 10000 lines"));
        }
        if number > 63999 || self.previous.is_some_and(|n| number <= n) {
            return Err(invalid(
                offset,
                "BASIC line number is out of range or order",
            ));
        }
        let length = self.output.len() + 5 + code.len();
        if length + 2 > MAX_SOURCE {
            return Err(resource("BASIC program exceeds 64 KiB"));
        }
        address_extent(self.base, length + 2 - self.prefix, offset)?;
        let next = u16::try_from(usize::from(self.base) + length - self.prefix)
            .map_err(|_| invalid(offset, "BASIC next-line address wraps its 16-bit memory"))?;
        self.output.extend(next.to_le_bytes());
        self.output.extend(number.to_le_bytes());
        self.output.extend_from_slice(code);
        self.output.push(0);
        self.lines += 1;
        self.previous = Some(number);
        Ok(())
    }

    fn finish(mut self) -> Vec<u8> {
        self.output.extend([0, 0]);
        self.output
    }
}

/// Convert canonical numbered text to a checked linked program.
pub fn encode(source: &str, options: Options) -> Result<Vec<u8>, OperationError> {
    bound(source.as_bytes(), MAX_SOURCE)?;
    let mut writer = Writer::new(options)?;
    let mut offset = 0;
    let mut work = 8 << 20;
    for raw in source.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\n', '\r']).trim_start_matches(' ');
        if !line.is_empty() {
            let digits = line.bytes().take_while(u8::is_ascii_digit).count();
            let number = line[..digits]
                .parse()
                .map_err(|_| invalid(offset, "expected a BASIC line number"))?;
            let body = line[digits..].trim_start_matches(' ');
            let code = tokenize(
                body,
                &writer.table,
                writer.options.profile,
                offset + digits,
                &mut work,
            )?;
            writer.push(number, &code, offset)?;
        }
        offset += raw.len();
    }
    Ok(writer.finish())
}

/// Reassemble checked raw lines without passing through a potentially ambiguous listing.
pub fn encode_raw(lines: &[RawLine], options: Options) -> Result<Vec<u8>, OperationError> {
    let mut writer = Writer::new(options)?;
    for (i, line) in lines.iter().enumerate() {
        if line.raw_hex.len() > MAX_SOURCE * 2 {
            return Err(resource("raw BASIC line exceeds 64 KiB"));
        }
        let raw = encoding::hex_decode(&line.raw_hex)
            .map_err(|_| invalid(i, "invalid raw BASIC line bytes"))?;
        if encoding::hex_encode(&raw) != line.raw_hex || raw.contains(&0) {
            return Err(invalid(
                i,
                "expected canonical hex without a BASIC line terminator",
            ));
        }
        lex(
            &raw,
            0,
            &writer.table,
            writer.options.profile,
            &mut String::new(),
        )?;
        writer.push(line.number, &raw, i)?;
    }
    Ok(writer.finish())
}
