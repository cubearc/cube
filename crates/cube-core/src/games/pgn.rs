//! Edwards PGN import with byte spans and bounded standard-chess replay.
use super::{
    MIB, Result,
    chess::{INITIAL_FEN, LegalBoard},
    limit,
};
use crate::formal_work::{Stop, Work, check_bytes, invalid, parameter};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const MAX_TEXT: usize = 64 * 1024;
const STANDARD_TAGS: &[&str] = &[
    "Event",
    "Site",
    "Date",
    "Round",
    "White",
    "Black",
    "Result",
    "WhiteTitle",
    "BlackTitle",
    "WhiteElo",
    "BlackElo",
    "WhiteUSCF",
    "BlackUSCF",
    "WhiteNA",
    "BlackNA",
    "WhiteType",
    "BlackType",
    "EventDate",
    "EventSponsor",
    "Section",
    "Stage",
    "Board",
    "Opening",
    "Variation",
    "SubVariation",
    "ECO",
    "NIC",
    "Time",
    "UTCTime",
    "UTCDate",
    "TimeControl",
    "SetUp",
    "FEN",
    "Termination",
    "Annotator",
    "Mode",
    "PlyCount",
];

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    #[serde(default = "strict")]
    pub strict: bool,
    #[serde(default)]
    pub legal_replay: bool,
    pub max_games: Option<usize>,
    pub max_tokens: Option<usize>,
    pub max_depth: Option<usize>,
    pub max_work: Option<usize>,
    pub max_report_bytes: Option<usize>,
}

const fn strict() -> bool {
    true
}

impl Default for Options {
    fn default() -> Self {
        Self {
            strict: true,
            legal_replay: false,
            max_games: None,
            max_tokens: None,
            max_depth: None,
            max_work: None,
            max_report_bytes: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Tag {
    pub span: Span,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommentStyle {
    Brace,
    Line,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Comment {
    pub span: Span,
    pub style: CommentStyle,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    Move {
        span: Span,
        san: String,
        uci: Option<String>,
    },
    Number {
        span: Span,
        number: u32,
        black: bool,
    },
    Comment {
        comment: Comment,
    },
    Nag {
        span: Span,
        number: u8,
    },
    Variation {
        span: Span,
        line: usize,
    },
}

#[derive(Debug, Eq, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parent {
    pub line: usize,
    pub move_index: usize,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub span: Span,
    pub parent: Option<Parent>,
    pub events: Vec<Event>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Game {
    pub span: Span,
    pub tags: Vec<Tag>,
    pub lines: Vec<Line>,
    pub result: String,
    pub result_span: Span,
    pub result_matches_tag: Option<bool>,
    pub legally_replayed: bool,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub games: Vec<Game>,
    pub trailing_comments: Vec<Comment>,
}

fn error(start: usize, message: &str) -> crate::errors::OperationError {
    invalid(message).offset(start as u64)
}

fn bounded(requested: Option<usize>, default: usize, name: &'static str) -> Result<usize> {
    let value = requested.unwrap_or(default);
    if value > default {
        return Err(parameter("PGN ceiling exceeds the hard limit").parameter(name));
    }
    Ok(value)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TokenKind {
    OpenTag,
    CloseTag,
    OpenLine,
    CloseLine,
    Quote,
    Comment,
    LineComment,
    Nag,
    MoveNumber,
    Atom,
}
#[derive(Clone, Copy)]
struct Token<'a> {
    kind: TokenKind,
    span: Span,
    text: &'a str,
}

struct Lexer<'a> {
    input: &'a str,
    position: usize,
    tokens_left: usize,
}

impl<'a> Lexer<'a> {
    fn quoted(&self, start: usize) -> Result<usize> {
        let bytes = self.input.as_bytes();
        let mut at = start + 1;
        while let Some(&byte) = bytes.get(at) {
            limit(at - start - 1, MAX_TEXT, "PGN tag value exceeds 64 KiB")?;
            match byte {
                b'"' => return Ok(at + 1),
                b'\\' => {
                    if !matches!(bytes.get(at + 1), Some(b'\\' | b'"')) {
                        return Err(error(at, "invalid PGN tag escape"));
                    }
                    at += 2;
                }
                byte if byte.is_ascii_control() => {
                    return Err(error(at, "control byte in PGN tag value"));
                }
                _ => at += 1,
            }
        }
        Err(error(start, "unterminated PGN tag value"))
    }

    fn comment(&self, start: usize, brace: bool) -> Result<usize> {
        let tail = &self.input.as_bytes()[start + 1..];
        let end = tail.iter().take(MAX_TEXT + 1).position(|&byte| {
            if brace {
                byte == b'}'
            } else {
                matches!(byte, b'\r' | b'\n')
            }
        });
        match end {
            Some(at) => Ok(start + 1 + at + usize::from(brace)),
            None if tail.len() > MAX_TEXT => {
                Err(crate::formal_work::resource("PGN comment exceeds 64 KiB"))
            }
            None if brace => Err(error(start, "unterminated PGN brace comment")),
            None => Ok(self.input.len()),
        }
    }

    fn number_tail(tail: &[u8]) -> Option<usize> {
        let digits = tail.iter().take_while(|b| b.is_ascii_digit()).count();
        if digits == 0 || tail.get(digits) != Some(&b'.') {
            return None;
        }
        let dots = tail[digits..].iter().take_while(|&&b| b == b'.').count();
        Some(digits + dots)
    }

    fn token(&mut self) -> Result<Option<Token<'a>>> {
        let bytes = self.input.as_bytes();
        while bytes
            .get(self.position)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.position += 1;
        }
        let at = self.position;
        let Some(&byte) = bytes.get(at) else {
            return Ok(None);
        };
        self.tokens_left = self
            .tokens_left
            .checked_sub(1)
            .ok_or_else(|| crate::formal_work::resource("PGN token budget exhausted"))?;
        let (kind, end) = match byte {
            b'[' => (TokenKind::OpenTag, at + 1),
            b']' => (TokenKind::CloseTag, at + 1),
            b'(' => (TokenKind::OpenLine, at + 1),
            b')' => (TokenKind::CloseLine, at + 1),
            b'"' => (TokenKind::Quote, self.quoted(at)?),
            b'{' => (TokenKind::Comment, self.comment(at, true)?),
            b';' => (TokenKind::LineComment, self.comment(at, false)?),
            b'$' => (
                TokenKind::Nag,
                at + 1
                    + bytes[at + 1..]
                        .iter()
                        .take_while(|b| b.is_ascii_digit())
                        .count(),
            ),
            b'%' => {
                return Err(error(
                    at,
                    "PGN escape lines are outside this import profile",
                ));
            }
            b if b.is_ascii_digit() && Self::number_tail(&bytes[at..]).is_some() => (
                TokenKind::MoveNumber,
                at + Self::number_tail(&bytes[at..]).expect("checked move number"),
            ),
            _ => {
                let count = bytes[at..]
                    .iter()
                    .take_while(|&&b| b.is_ascii_graphic() && !b"[](){};\"$%.<>".contains(&b))
                    .count();
                if count == 0 {
                    return Err(error(at, "unexpected PGN token"));
                }
                (TokenKind::Atom, at + count)
            }
        };
        limit(end - at, MAX_TEXT + 2, "PGN token exceeds 64 KiB")?;
        self.position = end;
        Ok(Some(Token {
            kind,
            span: Span { start: at, end },
            text: &self.input[at..end],
        }))
    }
}

fn comment(token: Token<'_>) -> Comment {
    let brace = token.kind == TokenKind::Comment;
    Comment {
        span: token.span,
        style: if brace {
            CommentStyle::Brace
        } else {
            CommentStyle::Line
        },
        text: token.text[1..token.text.len() - usize::from(brace)].into(),
    }
}

fn unescape(text: &str) -> String {
    let mut chars = text[1..text.len() - 1].chars();
    let mut output = String::with_capacity(text.len() - 2);
    while let Some(ch) = chars.next() {
        output.push(if ch == '\\' {
            chars.next().expect("lexer verified escape")
        } else {
            ch
        });
    }
    output
}

fn tag_name(text: &str) -> bool {
    text.as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

fn result(text: &str) -> bool {
    matches!(text, "1-0" | "0-1" | "1/2-1/2" | "*")
}
fn square(text: &[u8]) -> bool {
    matches!(text, [b'a'..=b'h', b'1'..=b'8'])
}

fn san(text: &str) -> Option<&str> {
    let core = ["!!", "??", "!?", "?!", "!", "?"]
        .into_iter()
        .find_map(|suffix| text.strip_suffix(suffix))
        .unwrap_or(text);
    let without_check = core.strip_suffix(['+', '#']).unwrap_or(core);
    if matches!(without_check, "O-O" | "O-O-O") {
        return Some(core);
    }
    let mut bytes = without_check.as_bytes();
    let promotion = matches!(bytes, [.., b'=', b'N' | b'B' | b'R' | b'Q']);
    if promotion {
        bytes = &bytes[..bytes.len() - 2]
    }
    let (prefix, destination) = bytes.split_at_checked(bytes.len().checked_sub(2)?)?;
    if !square(destination) {
        return None;
    }
    let valid = if let [b'N' | b'B' | b'R' | b'Q' | b'K', tail @ ..] = prefix {
        if promotion {
            return None;
        }
        matches!(
            tail.strip_suffix(b"x").unwrap_or(tail),
            [] | [b'a'..=b'h'] | [b'1'..=b'8'] | [b'a'..=b'h', b'1'..=b'8']
        )
    } else {
        (!promotion || matches!(destination[1], b'1' | b'8'))
            && matches!(prefix, [] | [b'a'..=b'h', b'x'])
    };
    valid.then_some(core)
}

fn move_number(token: Token<'_>) -> Result<Event> {
    let digits = token.text.trim_end_matches('.');
    let dots = token.text.len() - digits.len();
    let number = digits
        .parse()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(|| error(token.span.start, "invalid PGN move number"))?;
    if !matches!(dots, 1 | 3) {
        return Err(error(
            token.span.start,
            "move number requires one or three dots",
        ));
    }
    Ok(Event::Number {
        span: token.span,
        number,
        black: dots == 3,
    })
}

struct Parser<'a, 'w> {
    lexer: Lexer<'a>,
    lookahead: Option<Token<'a>>,
    work: &'w mut Work<'w>,
    strict: bool,
    max_depth: usize,
}

impl<'a> Parser<'a, '_> {
    fn take(&mut self) -> Result<Option<Token<'a>>> {
        self.work.charge(1).map_err(Stop::error)?;
        self.lookahead
            .take()
            .map(Some)
            .map_or_else(|| self.lexer.token(), Ok)
    }

    fn expect(&mut self, kind: TokenKind, start: usize) -> Result<Token<'a>> {
        self.take()?
            .filter(|token| token.kind == kind)
            .ok_or_else(|| error(start, "incomplete or malformed PGN tag"))
    }

    fn read_tag(&mut self, open: Span) -> Result<Tag> {
        let name = self.expect(TokenKind::Atom, open.start)?;
        if !tag_name(name.text) {
            return Err(error(name.span.start, "invalid PGN tag name"));
        }
        let value = self.expect(TokenKind::Quote, open.start)?;
        let close = self.expect(TokenKind::CloseTag, open.start)?;
        Ok(Tag {
            span: Span {
                start: open.start,
                end: close.span.end,
            },
            name: name.text.into(),
            value: unescape(value.text),
        })
    }

    fn header(&mut self) -> Result<(Vec<Tag>, Vec<Comment>)> {
        let mut tags = Vec::new();
        let mut comments = Vec::new();
        let mut seen = BTreeSet::new();
        while let Some(token) = self.take()? {
            match token.kind {
                TokenKind::OpenTag => {
                    let tag = self.read_tag(token.span)?;
                    if self.strict
                        && STANDARD_TAGS.contains(&tag.name.as_str())
                        && !seen.insert(tag.name.clone())
                    {
                        return Err(error(tag.span.start, "duplicate standard PGN tag"));
                    }
                    tags.push(tag);
                }
                TokenKind::Comment | TokenKind::LineComment => comments.push(comment(token)),
                _ => {
                    self.lookahead = Some(token);
                    break;
                }
            }
        }
        Ok((tags, comments))
    }

    fn line(
        &mut self,
        lines: &mut Vec<Line>,
        mut line: Line,
        mut board: Option<LegalBoard>,
        depth: usize,
    ) -> Result<(usize, Token<'a>)> {
        let here = lines.len();
        lines.push(Line {
            span: line.span,
            parent: None,
            events: Vec::new(),
        });
        let mut prior = None;
        let mut move_count = 0;
        let mut pending_number = false;
        while let Some(token) = self.take()? {
            let at = token.span.start;
            let event = match token.kind {
                TokenKind::Atom if depth == 0 && result(token.text) && !pending_number => {
                    line.span.end = token.span.end;
                    lines[here] = line;
                    return Ok((here, token));
                }
                TokenKind::CloseLine if depth > 0 && move_count > 0 && !pending_number => {
                    line.span.end = token.span.end;
                    lines[here] = line;
                    return Ok((here, token));
                }
                TokenKind::Atom => {
                    let notation =
                        san(token.text).ok_or_else(|| error(at, "malformed SAN move token"))?;
                    prior = board.clone();
                    let uci = if let Some(board) = &mut board {
                        self.work.charge(256).map_err(Stop::error)?;
                        Some(board.san(notation).map_err(|err| err.offset(at as u64))?)
                    } else {
                        None
                    };
                    move_count += 1;
                    pending_number = false;
                    Event::Move {
                        span: token.span,
                        san: token.text.into(),
                        uci,
                    }
                }
                TokenKind::OpenLine if move_count > 0 && !pending_number => {
                    limit(depth + 1, self.max_depth, "PGN variation depth exceeded")?;
                    let branch = Line {
                        span: token.span,
                        parent: Some(Parent {
                            line: here,
                            move_index: move_count - 1,
                        }),
                        events: Vec::new(),
                    };
                    let (branch, close) = self.line(lines, branch, prior.clone(), depth + 1)?;
                    Event::Variation {
                        span: Span {
                            start: at,
                            end: close.span.end,
                        },
                        line: branch,
                    }
                }
                TokenKind::MoveNumber if !pending_number => {
                    pending_number = true;
                    let event = move_number(token)?;
                    if let Event::Number { number, black, .. } = event
                        && board.as_ref().is_some_and(|b| b.turn() != (number, black))
                    {
                        return Err(error(at, "PGN move number disagrees with replayed turn"));
                    }
                    event
                }
                TokenKind::Comment | TokenKind::LineComment => Event::Comment {
                    comment: comment(token),
                },
                TokenKind::Nag if move_count > 0 && !pending_number => {
                    let number = token.text[1..]
                        .parse()
                        .map_err(|_| error(at, "NAG requires a decimal value in 0 through 255"))?;
                    Event::Nag {
                        span: token.span,
                        number,
                    }
                }
                _ => return Err(error(at, "unexpected PGN movetext token")),
            };
            line.events.push(event);
        }
        Err(error(
            line.span.start,
            "PGN game result or variation close is missing",
        ))
    }
}

fn starting_board(tags: &[Tag], strict: bool) -> Result<LegalBoard> {
    let fen = tags.iter().find(|tag| tag.name == "FEN");
    let setup = tags.iter().find(|tag| tag.name == "SetUp");
    match (setup.map(|tag| tag.value.as_str()), fen) {
        (Some("1"), Some(fen)) => {
            LegalBoard::load(&fen.value).map_err(|err| err.offset(fen.span.start as u64))
        }
        (None, Some(fen)) if !strict => {
            LegalBoard::load(&fen.value).map_err(|err| err.offset(fen.span.start as u64))
        }
        (None | Some("0"), None) => LegalBoard::load(INITIAL_FEN),
        _ => Err(invalid("PGN SetUp and FEN tags disagree")),
    }
}

/// Parse recorded games. Legal replay starts variations before the preceding move.
pub fn parse(input: &str, options: Options) -> Result<Report> {
    limit(input.len(), MIB, "PGN exceeds 1 MiB")?;
    let max_games = bounded(options.max_games, 100, "max_games")?;
    let max_tokens = bounded(options.max_tokens, 65_536, "max_tokens")?;
    let max_depth = bounded(options.max_depth, 32, "max_depth")?;
    let max_report = bounded(options.max_report_bytes, 8 * MIB, "max_report_bytes")?;
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, 16 * MIB, &mut cancelled)?;
    work.charge(input.len()).map_err(Stop::error)?;
    let mut parser = Parser {
        lexer: Lexer {
            input,
            position: 0,
            tokens_left: max_tokens,
        },
        lookahead: None,
        work: &mut work,
        strict: options.strict,
        max_depth,
    };
    let mut games = Vec::new();
    let trailing_comments = loop {
        let (tags, comments) = parser.header()?;
        if tags.is_empty() && parser.lookahead.is_none() {
            break comments;
        }
        limit(games.len() + 1, max_games, "PGN game budget exceeded")?;
        let start = tags
            .first()
            .map(|tag| tag.span.start)
            .into_iter()
            .chain(comments.first().map(|comment| comment.span.start))
            .chain(parser.lookahead.map(|token| token.span.start))
            .min()
            .unwrap_or(input.len());
        let board = options
            .legal_replay
            .then(|| starting_board(&tags, options.strict))
            .transpose()?;
        let mut lines = Vec::new();
        let span = Span { start, end: start };
        let root = Line {
            span,
            parent: None,
            events: comments
                .into_iter()
                .map(|comment| Event::Comment { comment })
                .collect(),
        };
        let (_, end) = parser.line(&mut lines, root, board, 0)?;
        let mut result_tags = tags.iter().filter(|tag| tag.name == "Result").peekable();
        let result_matches_tag = result_tags
            .peek()
            .is_some()
            .then(|| result_tags.all(|tag| tag.value == end.text));
        if options.strict && result_matches_tag == Some(false) {
            return Err(error(
                end.span.start,
                "PGN Result tag disagrees with movetext",
            ));
        }
        games.push(Game {
            span: Span {
                start,
                end: end.span.end,
            },
            tags,
            lines,
            result: end.text.into(),
            result_span: end.span,
            result_matches_tag,
            legally_replayed: options.legal_replay,
        });
    };
    let report = Report {
        games,
        trailing_comments,
    };
    check_bytes(&report, max_report)?;
    Ok(report)
}

struct Writer<'a, 'w> {
    output: String,
    work: &'a mut Work<'w>,
}

impl Writer<'_, '_> {
    fn append(&mut self, text: &str) -> Result<()> {
        limit(
            self.output.len().saturating_add(text.len()),
            MIB,
            "serialized PGN exceeds 1 MiB",
        )?;
        self.work.charge(text.len()).map_err(Stop::error)?;
        self.output.push_str(text);
        Ok(())
    }

    fn tag(&mut self, tag: &Tag) -> Result<()> {
        limit(tag.name.len(), MAX_TEXT, "PGN tag name exceeds 64 KiB")?;
        limit(tag.value.len(), MAX_TEXT, "PGN tag value exceeds 64 KiB")?;
        if !tag_name(&tag.name) || tag.value.bytes().any(|b| b.is_ascii_control()) {
            return Err(invalid("invalid serialized PGN tag"));
        }
        self.append("[")?;
        self.append(&tag.name)?;
        self.append(" \"")?;
        let mut start = 0;
        for (at, byte) in tag.value.bytes().enumerate() {
            if matches!(byte, b'\\' | b'"') {
                self.append(&tag.value[start..at])?;
                self.append("\\")?;
                start = at;
            }
        }
        self.append(&tag.value[start..])?;
        self.append("\"]\n")
    }

    fn comment(&mut self, comment: &Comment) -> Result<()> {
        limit(comment.text.len(), MAX_TEXT, "PGN comment exceeds 64 KiB")?;
        let (open, close) = match comment.style {
            CommentStyle::Brace if !comment.text.contains('}') => ("{", "} "),
            CommentStyle::Line if !comment.text.contains(['\r', '\n']) => (";", "\n"),
            _ => return Err(invalid("PGN comment contains its own closing delimiter")),
        };
        self.append(open)?;
        self.append(&comment.text)?;
        self.append(close)
    }

    fn line(
        &mut self,
        game: &Game,
        index: usize,
        visited: &mut [bool],
        depth: usize,
    ) -> Result<()> {
        limit(depth, 32, "PGN variation depth exceeded")?;
        let seen = visited
            .get_mut(index)
            .filter(|seen| !**seen)
            .ok_or_else(|| invalid("PGN variation line is missing, duplicated or cyclic"))?;
        *seen = true;
        let mut moves = 0usize;
        for event in &game.lines[index].events {
            self.work.charge(1).map_err(Stop::error)?;
            match event {
                Event::Move { san: text, .. } => {
                    if san(text).is_none() {
                        return Err(invalid("malformed SAN in PGN record"));
                    }
                    self.append(text)?;
                    self.append(" ")?;
                    moves += 1;
                }
                Event::Number { number, black, .. } => {
                    self.append(&format!("{number}{} ", if *black { "..." } else { "." }))?;
                }
                Event::Comment { comment } => self.comment(comment)?,
                Event::Nag { number, .. } => self.append(&format!("${number} "))?,
                Event::Variation { line, .. } => {
                    let parent = moves.checked_sub(1).map(|move_index| Parent {
                        line: index,
                        move_index,
                    });
                    let expected = game
                        .lines
                        .get(*line)
                        .and_then(|child| child.parent.as_ref());
                    if expected.is_none() || expected != parent.as_ref() {
                        return Err(invalid(
                            "PGN variation must undo its parent line's preceding move",
                        ));
                    }
                    self.append("(")?;
                    self.line(game, *line, visited, depth + 1)?;
                    self.append(") ")?;
                }
            }
        }
        Ok(())
    }

    fn game(&mut self, game: &Game) -> Result<()> {
        limit(
            game.lines.len(),
            65_536,
            "PGN record exceeds 65536 variation lines",
        )?;
        if game.lines.first().is_none_or(|root| root.parent.is_some()) || !result(&game.result) {
            return Err(invalid("PGN requires a root line and a valid result"));
        }
        for tag in &game.tags {
            self.tag(tag)?;
        }
        if !game.tags.is_empty() {
            self.append("\n")?
        }
        let mut visited = vec![false; game.lines.len()];
        self.line(game, 0, &mut visited, 0)?;
        if visited.contains(&false) {
            return Err(invalid("PGN record contains an unreferenced variation"));
        }
        self.append(&game.result)?;
        self.append("\n\n")
    }
}

/// Serialize the supported PGN subset with ordered tags and a validated variation tree.
/// Byte spans and prior replay flags are evidence from the original import.
pub fn format(record: &Report, options: Options) -> Result<String> {
    limit(record.games.len(), 100, "PGN exceeds 100 games")?;
    check_bytes(record, 8 * MIB)?;
    let mut cancelled = || false;
    let requested = options.max_work.unwrap_or(16 * MIB);
    let mut work = Work::new(options.max_work, 16 * MIB, &mut cancelled)?;
    let mut writer = Writer {
        output: String::new(),
        work: &mut work,
    };
    for game in &record.games {
        writer.game(game)?;
    }
    for comment in &record.trailing_comments {
        writer.comment(comment)?;
    }
    let output = writer.output;
    // The same parser checks token structure, strict tags and optional legal replay.
    parse(
        &output,
        Options {
            max_work: Some(requested - work.used()),
            ..options
        },
    )?;
    Ok(output)
}
