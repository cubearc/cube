//! Atari BASIC Revision B/C SAVE vector, variable and statement tables.
use super::layout::{Span, bound, invalid, le16, resource, slice};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt::Write;

const STATEMENTS: &str = "REM|DATA|INPUT|COLOR|LIST|ENTER|LET|IF|FOR|NEXT|GOTO|GO TO|GOSUB|TRAP|BYE|CONT|COM|CLOSE|CLR|DEG|DIM|END|NEW|OPEN|LOAD|SAVE|STATUS|NOTE|POINT|XIO|ON|POKE|PRINT|RAD|READ|RESTORE|RETURN|RUN|STOP|POP|?|GET|PUT|GRAPHICS|PLOT|POSITION|DOS|DRAWTO|SETCOLOR|LOCATE|SOUND|LPRINT|CSAVE|CLOAD||ERROR-";
const EXPRESSIONS: &str = ",|$|:|;||GOTO|GOSUB|TO|STEP|THEN|#|<=|<>|>=|<|>|=|^|*|+|-|/|NOT|OR|AND|(|)|=|=|<=|<>|>=|<|>|=|+|-|(|(|(|(|(|,|STR$|CHR$|USR|ASC|VAL|LEN|ADR|ATN|COS|PEEK|SIN|RND|FRE|EXP|LOG|CLOG|SQR|SGN|ABS|INT|PADDLE|STICK|PTRIG|STRIG";

#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    RevisionB,
    RevisionC,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VariableValue {
    Scalar {
        decimal: String,
    },
    Array {
        dimensioned: bool,
        storage_offset: u16,
        first: u16,
        second: u16,
    },
    String {
        dimensioned: bool,
        storage_offset: u16,
        length: u16,
        capacity: u16,
    },
}

#[derive(Serialize, JsonSchema)]
pub struct Variable {
    pub index: u8,
    pub name: String,
    pub name_source: Span,
    pub value_source: Span,
    pub value: VariableValue,
}

#[derive(Serialize, JsonSchema)]
pub struct Statement {
    pub source: Span,
    pub code: u8,
    pub raw_hex: String,
    pub references: Vec<u8>,
}

#[derive(Serialize, JsonSchema)]
pub struct Line {
    pub number: u16,
    pub source: Span,
    pub statements: Vec<Statement>,
}

#[derive(Serialize, JsonSchema)]
pub struct Report {
    pub profile: Profile,
    pub names: Span,
    pub values: Span,
    pub program: Span,
    pub current_offset: u32,
    pub variables: Vec<Variable>,
    pub lines: Vec<Line>,
    pub listing: String,
}

fn decimal(data: &[u8], offset: usize) -> Result<String, OperationError> {
    let sign = data[0] & 128 != 0;
    let exponent = data[0] & 127;
    if data[1..].iter().any(|&byte| byte >> 4 > 9 || byte & 15 > 9) {
        return Err(invalid(offset, "invalid Atari packed BCD digit"));
    }
    if data[0] == 0 && data[1] == 0 {
        return Ok("0".to_owned());
    }
    if !(15..=113).contains(&exponent) || data[1] == 0 {
        return Err(invalid(
            offset,
            "Atari BCD exponent or first digit pair is outside its normalized range",
        ));
    }
    let digits = encoding::hex_encode(&data[1..]);
    let point = (i32::from(exponent) - 63) * 2;
    let mut text = String::new();
    if point < 1 {
        text.push_str("0.");
        text.extend(std::iter::repeat_n('0', (-point) as usize));
        text.push_str(&digits);
    } else if point >= 10 {
        text.push_str(&digits);
        text.extend(std::iter::repeat_n('0', (point - 10) as usize));
    } else {
        let (before, after) = digits.split_at(point as usize);
        text.push_str(before);
        text.push('.');
        text.push_str(after);
    }
    let (integer, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let integer = integer.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    let mut value = String::new();
    if sign {
        value.push('-');
    }
    value.push_str(if integer.is_empty() { "0" } else { integer });
    if !fraction.is_empty() {
        value.push('.');
        value.push_str(fraction);
    }
    Ok(value)
}

fn variables(
    data: &[u8],
    start: usize,
    end: usize,
    values: usize,
    program: usize,
) -> Result<Vec<Variable>, OperationError> {
    let (records, remainder) = data[values..program].as_chunks::<8>();
    if !remainder.is_empty() || records.len() > 128 {
        return Err(invalid(
            values,
            "invalid Atari BASIC variable-values table length",
        ));
    }
    let mut pos = start;
    let mut result = Vec::with_capacity(records.len());
    for (index, record) in records.iter().enumerate() {
        let last = data[pos..end]
            .iter()
            .position(|&byte| byte >= 128)
            .ok_or_else(|| invalid(pos, "unterminated Atari BASIC variable name"))?;
        let name = data[pos..=pos + last]
            .iter()
            .map(|&byte| byte & 127)
            .collect::<Vec<_>>();
        if name.is_empty()
            || !name[0].is_ascii_uppercase()
            || !name.iter().all(|byte| {
                byte.is_ascii_uppercase() || byte.is_ascii_digit() || matches!(byte, b'(' | b'$')
            })
        {
            return Err(invalid(pos, "invalid Atari BASIC variable spelling"));
        }
        let offset = values + index * 8;
        if usize::from(record[1]) != index {
            return Err(invalid(
                offset + 1,
                "Atari BASIC variable index disagrees with its position",
            ));
        }
        let value = match record[0] {
            0 => VariableValue::Scalar {
                decimal: decimal(&record[2..], offset + 2)?,
            },
            ty @ (0x40 | 0x41) => VariableValue::Array {
                dimensioned: ty == 0x41,
                storage_offset: le16(record, 2)?,
                first: le16(record, 4)?,
                second: le16(record, 6)?,
            },
            ty @ (0x80 | 0x81) => {
                let length = le16(record, 4)?;
                let capacity = le16(record, 6)?;
                if ty == 0x81 && length > capacity {
                    return Err(invalid(offset + 4, "Atari string length exceeds capacity"));
                }
                VariableValue::String {
                    dimensioned: ty == 0x81,
                    storage_offset: le16(record, 2)?,
                    length,
                    capacity,
                }
            }
            _ => return Err(invalid(offset, "unknown Atari BASIC variable type")),
        };
        result.push(Variable {
            index: index as u8,
            name: String::from_utf8(name).expect("validated ASCII"),
            name_source: Span::new(pos, last + 1),
            value_source: Span::new(offset, 8),
            value,
        });
        pos += last + 1;
    }
    if pos != end {
        return Err(invalid(pos, "Atari BASIC name and value counts differ"));
    }
    Ok(result)
}

fn literal(text: &mut String, data: &[u8]) {
    for &byte in data {
        if (32..127).contains(&byte) {
            text.push(char::from(byte));
        } else {
            write!(text, "\\x{byte:02X}").expect("string write");
        }
    }
}

fn statement(
    data: &[u8],
    offset: usize,
    names: &[&str],
    expressions: &[&str],
    variables: &[Variable],
    listing: &mut String,
    last: bool,
) -> Result<Statement, OperationError> {
    let code = data[0];
    let keyword = names
        .get(usize::from(code))
        .ok_or_else(|| invalid(offset, "unknown Atari BASIC statement token"))?;
    if !keyword.is_empty() {
        listing.push_str(keyword);
    }
    let mut references = Vec::new();
    let tail = &data[1..];
    let end_token = if last { 0x16 } else { 0x14 };
    if matches!(code, 0 | 1 | 0x37) {
        let raw = tail
            .strip_suffix(&[0x9b])
            .ok_or_else(|| invalid(offset, "unterminated Atari BASIC raw statement"))?;
        listing.push(' ');
        literal(listing, raw);
    } else {
        if !tail.is_empty() && !keyword.is_empty() && tail != [end_token] {
            listing.push(' ');
        }
        let mut i = 0;
        while i < tail.len() {
            let token = tail[i];
            i += 1;
            let at = offset + i;
            match token {
                0x0e => {
                    listing.push_str(&decimal(slice(tail, i, 6)?, at + 1)?);
                    i += 6;
                }
                0x0f => {
                    let bytes = usize::from(slice(tail, i, 1)?[0]);
                    listing.push('"');
                    literal(listing, slice(tail, i + 1, bytes)?);
                    listing.push('"');
                    i += bytes + 1;
                }
                0x14 | 0x16 if token == end_token && i == tail.len() => {}
                0x14 | 0x16 => {
                    return Err(invalid(
                        at,
                        "Atari BASIC separator disagrees with statement boundary",
                    ));
                }
                0x12..=0x54 => listing.push_str(expressions[usize::from(token - 0x12)]),
                0x80..=0xff => {
                    let index = token & 127;
                    let variable = variables
                        .get(usize::from(index))
                        .ok_or_else(|| invalid(at, "Atari BASIC variable index is out of range"))?;
                    listing.push_str(variable.name.trim_end_matches('('));
                    references.push(index);
                }
                _ => return Err(invalid(at, "unknown Atari BASIC expression token")),
            }
            if listing.len() > 1 << 20 {
                return Err(resource("Atari BASIC listing exceeds 1 MiB"));
            }
        }
        if tail.last().copied() != Some(end_token) {
            return Err(invalid(offset, "Atari BASIC statement lacks its end token"));
        }
    }
    Ok(Statement {
        source: Span::new(offset, data.len()),
        code,
        raw_hex: encoding::hex_encode(data),
        references,
    })
}

/// Inspect a SAVE file using a required dialect and its exact relative indices.
pub fn inspect(data: &[u8], options: Options) -> Result<Report, OperationError> {
    bound(data, 1 << 16)?;
    slice(data, 0, 14)?;
    let base = le16(data, 2)?;
    let valid_base = match options.profile {
        Profile::RevisionB => base >= 256,
        Profile::RevisionC => base == 256,
    };
    if le16(data, 0)? != 0 || !valid_base {
        return Err(invalid(0, "invalid Atari BASIC SAVE vector base"));
    }
    let pointer = |offset| {
        le16(data, offset)?
            .checked_sub(base)
            .map(|relative| usize::from(relative) + 14)
            .ok_or_else(|| {
                invalid(
                    offset,
                    "Atari BASIC SAVE vector precedes the variable table",
                )
            })
    };
    let (end, values, program, current, limit) = (
        pointer(4)?,
        pointer(6)?,
        pointer(8)?,
        pointer(10)?,
        pointer(12)?,
    );
    if !(14 <= end
        && end <= values
        && values <= program
        && program <= current
        && current <= limit
        && limit == data.len())
        || (end < values && data[end] != 0)
    {
        return Err(invalid(
            4,
            "overlapping, truncated or unterminated Atari BASIC SAVE sections",
        ));
    }
    let variables = variables(data, 14, end, values, program)?;
    let names: Vec<_> = STATEMENTS.split('|').collect();
    let expressions: Vec<_> = EXPRESSIONS.split('|').collect();
    let mut lines = Vec::new();
    let mut listing = String::new();
    let mut offset = program;
    let mut previous = None;
    let mut total = 0;
    let mut seen_current = current == limit;
    while offset < limit {
        let head = slice(data, offset, 3)?;
        let number = le16(head, 0)?;
        let length = usize::from(head[2]);
        if length < 5
            || number > 32768
            || previous.is_some_and(|n| number <= n)
            || (number == 32768 && offset + length != limit)
        {
            return Err(invalid(
                offset,
                "invalid Atari BASIC line length, number or order",
            ));
        }
        if offset == current {
            seen_current = true;
        }
        let line = slice(data, offset, length)?;
        let mut immediate = String::new();
        let text = if number == 32768 {
            &mut immediate
        } else {
            &mut listing
        };
        write!(text, "{number} ").expect("string write");
        let mut statements = Vec::new();
        let mut start = 3;
        while start < length {
            let finish = usize::from(line[start]);
            if finish < start + 2 || finish > length {
                return Err(invalid(
                    offset + start,
                    "Atari BASIC statement crosses its line",
                ));
            }
            total += 1;
            if total > 10000 {
                return Err(resource("Atari BASIC program exceeds 10000 statements"));
            }
            if !statements.is_empty() {
                text.push(':');
            }
            statements.push(statement(
                &line[start + 1..finish],
                offset + start + 1,
                &names,
                &expressions,
                &variables,
                text,
                finish == length,
            )?);
            start = finish;
        }
        text.push('\n');
        if text.len() > 1 << 20 {
            return Err(resource("Atari BASIC listing exceeds 1 MiB"));
        }
        lines.push(Line {
            number,
            source: Span::new(offset, length),
            statements,
        });
        previous = Some(number);
        offset += length;
    }
    if !seen_current {
        return Err(invalid(
            10,
            "Atari BASIC current vector is outside line boundaries",
        ));
    }
    Ok(Report {
        profile: options.profile,
        names: Span::new(14, end - 14),
        values: Span::new(values, program - values),
        program: Span::new(program, limit - program),
        current_offset: current as u32,
        variables,
        lines,
        listing,
    })
}
