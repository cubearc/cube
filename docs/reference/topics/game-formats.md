# Game formats and combinatorial operations

Use the game profiles to read chess records, check existing grid clues, count
nonogram line completions or reproduce a card shuffle. Choose a named request
with `cube game profile` or call the same operations through the SDKs.
[Operation contracts](../operations.md) define the input and result schemas.

## Read and replay standard chess

| Command after `cube game profile` | Result |
| --- | --- |
| `fen-parse` | The expanded position, canonical six-field FEN and evidence of local validity. Each expanded rank contains eight piece letters or dots. |
| `fen-format` | Canonical FEN from the expanded position with ordered castling rights and decimal counters. |
| `chess-moves` | Legal moves in sorted UCI order, along with check, checkmate and stalemate flags. |
| `chess-apply` | The same report after applying up to 4,096 explicit UCI moves. |

FEN syntax and position validity have separate results. The FEN parser accepts
a board of eight ranks, one side to move, distinct standard castling flags, a
rank-three or rank-six en passant target or `-`, and unsigned 32-bit counters.
The fullmove counter starts at one. Local validity checks for exactly one king
per side, nonadjacent kings and no pawns on the first or eighth ranks. Move
generation also validates king attacks, standard castling configuration and the
en passant pawn and target. A supplied position alone cannot establish its
history or whether a repetition or move-count rule ended the game. The
move engine uses cozy-chess 0.3.4 with its portable defaults. [Edwards' FEN and PGN specification](https://www.saremba.de/chessgml/standards/pgn/pgn-complete.htm), [cozy-chess source](https://github.com/analog-hors/cozy-chess/tree/1d8a04d1510071931132ce11e988ced0d41807c8)

```sh
cube game profile chess-apply \
  --text '{"inputs":{"fen":"7k/8/8/8/8/8/8/K7 w - - 0 1","moves":["a1a2"]},"parameters":{}}'
```

The result has Black to move and reports `h8g7`, `h8g8` and `h8h7`.

## Preserve PGN source evidence

`pgn-parse` takes UTF-8 PGN text. It preserves ordered tags, comments, numeric
annotation glyphs, move numbers, results and half-open byte spans. Variations are
indexed lines. Each line identifies the parent line and the preceding move to
undo, using zero-based indices. Brace and line comments preserve their content.
Movetext uses SAN tokens with optional annotation suffixes and move numbers with
one or three dots. Percent escape lines are outside this profile.

Strict mode is enabled by default. It rejects duplicate standard tags and a
mismatch between the Result tag and movetext. Set `legal_replay` to verify every
SAN move, including its capture and check suffixes, from the initial standard
position or an explicitly tagged FEN position. Every variation starts before
the preceding move on its parent line. The game result remains evidence from
the file.

`pgn-format` writes the same supported subset from a parsed `record`. It orders
tags as supplied and normalizes whitespace while preserving comments and
variations. The formatter validates the tree and emits fresh text. Original
byte spans still describe the input from the earlier parse.

PGN parsing accepts up to 1 MiB of text, 100 games, 65,536 tokens, 32 levels of
variations and 64 KiB per token or comment. The report is capped at 8 MiB.
Options can lower the game, token, depth, report and work ceilings. Play applies
its native limits and requires explicit consent for private PGN captures.

## Validate grid clues

`latin-square` checks rows and columns. `sudoku` also checks a region partition.
Each grid uses a square `size` in 1–64 and a flat row-major array of
`size × size` integer cells. Zero denotes an empty cell. Symbols range from one
through the grid size. Results are `complete`, `partial` or `invalid`.
For each duplicate the report gives the later cell and the first cell in its
unit. Reports order evidence by cell, then by row, column and region.

Sudoku defaults to `standard9x9`. Supply the `explicit` layout for other
partitions, with `size` equally sized lists of zero-based row-major indices.
Every cell must belong to exactly one region. Partial consistency describes
the supplied clues. The validator does not attempt a completion.

## Count nonogram line completions

`nonogram-line` accepts up to 256 cells and ordered positive runs separated by
at least one empty cell. Use `unknown`, `empty` and `filled` for the known cells.
The result gives the exact unsigned 128-bit count and cells that are forced
across every completion. An empty clue list requires an all-empty line.
An impossible line returns `no_solution`, while work exhaustion and count
overflow return a resource error.

Set `enumerate` to list up to 1,000 exact completions using dots and hash marks.
The listing has its own completeness flag. Large counts appear as exact decimal
strings in JavaScript and canonical JSON and as Python integers in the native SDK.

## Reproduce a shuffle

`shuffle-cards` takes up to 256 distinct caller IDs or the `standard52` deck.
The standard preset has clubs, diamonds, hearts and spades in that order, with
ranks A, 2 through 10, J, Q and K within each suit. A permutation names each
output card by its zero-based source index. Request `inverse` to apply its inverse.

Faro-out starts with the first half and Faro-in with the second. Both require
an even deck and interleave its two exact halves. Fisher–Yates uses explicit
unsigned 32-bit words or a named seeded MT19937 or xorshift32 profile.
Rejection sampling discards words outside the largest divisible range for each
swap. The report lists every consumed word, including rejected draws. The
xorshift32 profile accounts for its nonzero state space. At most 65,536 words
are consumed. A depleted stream returns a resource error.
