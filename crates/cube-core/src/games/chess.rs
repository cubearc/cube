//! Standard FEN and legal chess moves backed by portable cozy-chess.
use super::{MIB, Options, Result, limit};
use crate::formal_work::{Stop, Work, check_bytes, invalid, resource};
use cozy_chess::{
    Board, Color, Move, Piece,
    util::{display_san_move, display_uci_move, parse_san_move, parse_uci_move},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const INITIAL_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    White,
    Black,
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fen {
    /// Eight expanded ranks from rank eight to rank one, with dots for empty squares.
    pub ranks: [String; 8],
    pub active_color: Side,
    pub castling: String,
    pub en_passant: Option<String>,
    pub halfmove_clock: u32,
    #[schemars(range(min = 1))]
    pub fullmove_number: u32,
}

#[derive(Debug, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LocalIssue {
    WhiteKingCount,
    BlackKingCount,
    AdjacentKings,
    PawnOnBackRank,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Position {
    pub position: Fen,
    pub fen: String,
    pub locally_valid: bool,
    pub issues: Vec<LocalIssue>,
}

fn piece(byte: u8) -> bool {
    b"PNBRQKpnbrqk".contains(&byte)
}

fn expand_rank(rank: &str) -> Result<String> {
    let mut output = String::with_capacity(8);
    let mut previous_digit = false;
    for byte in rank.bytes() {
        match byte {
            b'1'..=b'8' if !previous_digit => {
                for _ in 0..byte - b'0' {
                    output.push('.');
                }
            }
            byte if piece(byte) => output.push(char::from(byte)),
            _ => return Err(invalid("invalid FEN rank symbol or empty-square run")),
        }
        if output.len() > 8 {
            return Err(invalid("FEN rank exceeds eight files"));
        }
        previous_digit = byte.is_ascii_digit();
    }
    if output.len() != 8 {
        return Err(invalid("FEN rank must cover eight files"));
    }
    Ok(output)
}

fn castling(raw: &str) -> Result<String> {
    if raw == "-" {
        return Ok(raw.into());
    }
    let mut mask = 0u8;
    for byte in raw.bytes() {
        let index = b"KQkq"
            .iter()
            .position(|&flag| flag == byte)
            .ok_or_else(|| invalid("unknown standard FEN castling flag"))?;
        if mask & (1 << index) != 0 {
            return Err(invalid("duplicate FEN castling flag"));
        }
        mask |= 1 << index;
    }
    if mask == 0 {
        return Err(invalid("missing FEN castling field"));
    }
    Ok(b"KQkq"
        .iter()
        .enumerate()
        .filter(|(index, _)| mask & (1 << index) != 0)
        .map(|(_, &c)| char::from(c))
        .collect())
}

fn target(raw: &str) -> Result<Option<String>> {
    match raw.as_bytes() {
        b"-" => Ok(None),
        [b'a'..=b'h', b'3' | b'6'] => Ok(Some(raw.into())),
        _ => Err(invalid(
            "FEN en passant target requires a square on rank three or six",
        )),
    }
}

fn counter(raw: &str) -> Result<u32> {
    if !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_digit()) {
        raw.parse()
            .map_err(|_| invalid("FEN counter exceeds the u32 range"))
    } else {
        Err(invalid("FEN counter must contain decimal digits"))
    }
}

fn parse_fields(input: &str) -> Result<Fen> {
    limit(input.len(), 4096, "FEN exceeds 4096 bytes")?;
    let mut fields = input.split_ascii_whitespace();
    let [board, side, castles, ep, half, full] =
        std::array::from_fn(|_| fields.next().unwrap_or(""));
    if full.is_empty() || fields.next().is_some() {
        return Err(invalid("FEN requires exactly six fields"));
    }
    let mut raw_ranks = board.split('/');
    let mut ranks = std::array::from_fn(|_| String::new());
    for rank in &mut ranks {
        *rank = expand_rank(raw_ranks.next().unwrap_or(""))?;
    }
    if raw_ranks.next().is_some() {
        return Err(invalid("FEN requires eight ranks"));
    }
    let active_color = match side {
        "w" => Side::White,
        "b" => Side::Black,
        _ => return Err(invalid("FEN side must be w or b")),
    };
    let fullmove_number = counter(full)?;
    if fullmove_number == 0 {
        return Err(invalid("FEN fullmove number must be positive"));
    }
    Ok(Fen {
        ranks,
        active_color,
        castling: castling(castles)?,
        en_passant: target(ep)?,
        halfmove_clock: counter(half)?,
        fullmove_number,
    })
}

fn position_fields(fen: &Fen) -> Result<String> {
    let mut fields = String::new();
    for (index, rank) in fen.ranks.iter().enumerate() {
        if rank.len() != 8 || !rank.bytes().all(|b| b == b'.' || piece(b)) {
            return Err(invalid("each expanded FEN rank needs eight pieces or dots"));
        }
        if index != 0 {
            fields.push('/');
        }
        let mut empties = 0;
        for byte in rank.bytes().chain(*b"/") {
            if byte == b'.' {
                empties += 1;
                continue;
            }
            if empties != 0 {
                fields.push(char::from(b'0' + empties));
                empties = 0;
            }
            if byte != b'/' {
                fields.push(char::from(byte));
            }
        }
    }
    let castles = castling(&fen.castling)?;
    if let Some(ep) = &fen.en_passant
        && target(ep)?.is_none()
    {
        return Err(invalid("use null for an absent FEN en passant target"));
    }
    let side = if fen.active_color == Side::White {
        'w'
    } else {
        'b'
    };
    Ok(format!(
        "{fields} {side} {castles} {}",
        fen.en_passant.as_deref().unwrap_or("-")
    ))
}

fn issues(fen: &Fen) -> Vec<LocalIssue> {
    let mut white = Vec::new();
    let mut black = Vec::new();
    let mut back_rank_pawn = false;
    for (row, rank) in fen.ranks.iter().enumerate() {
        for (column, byte) in rank.bytes().enumerate() {
            match byte {
                b'K' => white.push((row, column)),
                b'k' => black.push((row, column)),
                b'p' | b'P' if matches!(row, 0 | 7) => back_rank_pawn = true,
                _ => (),
            }
        }
    }
    let mut issues = Vec::new();
    if white.len() != 1 {
        issues.push(LocalIssue::WhiteKingCount);
    }
    if black.len() != 1 {
        issues.push(LocalIssue::BlackKingCount);
    }
    if let ([(wr, wc)], [(br, bc)]) = (white.as_slice(), black.as_slice())
        && wr.abs_diff(*br) <= 1
        && wc.abs_diff(*bc) <= 1
    {
        issues.push(LocalIssue::AdjacentKings);
    }
    if back_rank_pawn {
        issues.push(LocalIssue::PawnOnBackRank);
    }
    issues
}

fn normalize(fen: Fen) -> Result<Position> {
    let fields = position_fields(&fen)?;
    if fen.fullmove_number == 0 {
        return Err(invalid("FEN fullmove number must be positive"));
    }
    let text = format!("{fields} {} {}", fen.halfmove_clock, fen.fullmove_number);
    let issues = issues(&fen);
    Ok(Position {
        position: fen,
        fen: text,
        locally_valid: issues.is_empty(),
        issues,
    })
}

/// Parse strict six-field FEN and report structural local validity separately.
pub fn parse(input: &str, options: Options) -> Result<Position> {
    limit(input.len(), 4096, "FEN exceeds 4096 bytes")?;
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, 65_536, &mut cancelled)?;
    work.charge(input.len() + 64).map_err(Stop::error)?;
    normalize(parse_fields(input)?)
}

/// Format an expanded position as canonical six-field FEN.
pub fn format(fen: Fen, options: Options) -> Result<Position> {
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, 65_536, &mut cancelled)?;
    work.charge(64 + fen.castling.len() + fen.en_passant.as_ref().map_or(0, String::len))
        .map_err(Stop::error)?;
    let castles = castling(&fen.castling)?;
    normalize(Fen {
        castling: castles,
        ..fen
    })
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct LegalReport {
    pub position: Position,
    pub moves: Vec<String>,
    pub check: bool,
    pub checkmate: bool,
    pub stalemate: bool,
}

#[derive(Clone)]
pub(super) struct LegalBoard {
    board: Board,
    halfmove: u32,
    fullmove: u32,
}

impl LegalBoard {
    pub(super) fn load(input: &str) -> Result<Self> {
        let position = parse_fields(input)?;
        if !issues(&position).is_empty() {
            return Err(invalid("FEN fails local chess position validation"));
        }
        let fields = position_fields(&position)?;
        // Keep unsigned 32-bit counters independently from the backend's game-history counters.
        let board = Board::from_fen(&format!("{fields} 0 1"), false)
            .map_err(|_| invalid("position fails standard chess move-generation validation"))?;
        for color in [Color::White, Color::Black] {
            let rights = board.castle_rights(color);
            if (rights.short.is_some() || rights.long.is_some())
                && board.king(color).file() != cozy_chess::File::E
            {
                return Err(invalid(
                    "standard castling rights require the king on its home square",
                ));
            }
        }
        Ok(Self {
            board,
            halfmove: position.halfmove_clock,
            fullmove: position.fullmove_number,
        })
    }

    fn apply_move(&mut self, mv: Move) -> Result<()> {
        let piece = self
            .board
            .piece_on(mv.from)
            .expect("legal move has a piece");
        let capture = self.board.color_on(mv.to) == Some(!self.board.side_to_move());
        self.halfmove = if piece == Piece::Pawn || capture {
            0
        } else {
            self.halfmove
                .checked_add(1)
                .ok_or_else(|| resource("FEN halfmove clock would overflow"))?
        };
        if self.board.side_to_move() == Color::Black {
            self.fullmove = self
                .fullmove
                .checked_add(1)
                .ok_or_else(|| resource("FEN fullmove number would overflow"))?;
        }
        self.board.play_unchecked(mv);
        self.board.set_halfmove_clock(0);
        self.board.set_fullmove_number(1);
        Ok(())
    }

    pub(super) fn turn(&self) -> (u32, bool) {
        (self.fullmove, self.board.side_to_move() == Color::Black)
    }

    pub(super) fn san(&mut self, san: &str) -> Result<String> {
        let mv = parse_san_move(&self.board, san)
            .map_err(|_| invalid("SAN is illegal or ambiguous in this position"))?;
        if display_san_move(&self.board, mv).to_string() != san {
            return Err(invalid(
                "SAN capture, disambiguation or check suffix disagrees with the legal move",
            ));
        }
        let uci = display_uci_move(&self.board, mv).to_string();
        self.apply_move(mv)?;
        Ok(uci)
    }

    fn uci(&mut self, text: &str) -> Result<()> {
        let mv =
            parse_uci_move(&self.board, text).map_err(|_| invalid("invalid standard UCI move"))?;
        if display_uci_move(&self.board, mv).to_string() != text || !self.board.is_legal(mv) {
            return Err(invalid(
                "UCI move is illegal or uses a nonstandard representation",
            ));
        }
        self.apply_move(mv)
    }

    fn report(&self, work: &mut Work<'_>) -> Result<LegalReport> {
        let serialized = self.board.to_string();
        let mut fields = parse_fields(&serialized)?;
        fields.halfmove_clock = self.halfmove;
        fields.fullmove_number = self.fullmove;
        let position = normalize(fields)?;
        let mut moves = Vec::new();
        self.board.generate_moves(|batch| {
            for mv in batch {
                if moves.len() == 257 {
                    return true;
                }
                moves.push(display_uci_move(&self.board, mv).to_string());
            }
            false
        });
        limit(moves.len(), 256, "legal move list exceeds 256 candidates")?;
        work.charge(moves.len()).map_err(Stop::error)?;
        moves.sort_unstable();
        let check = !self.board.checkers().is_empty();
        Ok(LegalReport {
            position,
            check,
            checkmate: check && moves.is_empty(),
            stalemate: !check && moves.is_empty(),
            moves,
        })
    }
}

/// Generate sorted legal standard UCI moves and local terminal-position facts.
pub fn moves(fen: &str, options: Options) -> Result<LegalReport> {
    apply(fen, &[], options)
}

/// Apply all supplied UCI moves and report the final local position.
pub fn apply(fen: &str, moves: &[String], options: Options) -> Result<LegalReport> {
    limit(fen.len(), 4096, "FEN exceeds 4096 bytes")?;
    limit(moves.len(), 4096, "chess replay exceeds 4096 moves")?;
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, MIB, &mut cancelled)?;
    work.charge(fen.len()).map_err(Stop::error)?;
    let mut board = LegalBoard::load(fen)?;
    for (index, mv) in moves.iter().enumerate() {
        if !(4..=5).contains(&mv.len()) {
            return Err(
                invalid("standard UCI requires four or five ASCII characters").offset(index as u64),
            );
        }
        work.charge(1).map_err(Stop::error)?;
        board.uci(mv).map_err(|err| err.offset(index as u64))?;
    }
    let report = board.report(&mut work)?;
    check_bytes(&report, MIB)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perft(board: &Board, depth: u8) -> u64 {
        if depth == 0 {
            return 1;
        }
        let mut count = 0;
        board.generate_moves(|batch| {
            for mv in batch {
                let mut next = board.clone();
                next.play_unchecked(mv);
                count += perft(&next, depth - 1);
            }
            false
        });
        count
    }

    #[test]
    fn standard_perft_matches_independent_chess_engine_vectors() {
        let initial = LegalBoard::load(INITIAL_FEN).unwrap();
        assert_eq!(
            (1..=4)
                .map(|d| perft(&initial.board, d))
                .collect::<Vec<_>>(),
            [20, 400, 8_902, 197_281]
        );
        let kiwipete = LegalBoard::load(
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        )
        .unwrap();
        assert_eq!(
            (1..=3)
                .map(|d| perft(&kiwipete.board, d))
                .collect::<Vec<_>>(),
            [48, 2_039, 97_862]
        );
    }
}
