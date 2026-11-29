use cube_core::{
    errors::ErrorCode,
    games::{Options, cards, chess, grids, nonogram, pgn},
};

#[test]
fn fen_separates_syntax_from_local_validity_and_keeps_u32_counters() {
    let original = "r3k2r/8/8/8/8/8/8/R3K2R w qKkQ - 004294967295 00001";
    let parsed = chess::parse(original, Options::default()).unwrap();
    assert!(parsed.locally_valid);
    assert_eq!(parsed.fen, "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 4294967295 1");
    assert_eq!(
        chess::format(parsed.position, Options::default())
            .unwrap()
            .fen,
        parsed.fen
    );
    let invalid = chess::parse("8/8/8/8/8/8/4k3/P3K3 w - - 0 1", Options::default()).unwrap();
    assert_eq!(
        invalid.issues,
        [
            chess::LocalIssue::AdjacentKings,
            chess::LocalIssue::PawnOnBackRank
        ]
    );
    for malformed in [
        "8/8/8/8/8/8/8/44 w - - 0 1",
        "8/8/8/8/8/8/8/8 r - - 0 1",
        "8/8/8/8/8/8/8/8 w QQ - 0 1",
        "8/8/8/8/8/8/8/8 w - a5 0 1",
        "8/8/8/8/8/8/8/8 w - - -1 1",
        "8/8/8/8/8/8/8/8 w - - 0 0",
        "8/8/8/8/8/8/8/8 w - - 0 4294967296",
    ] {
        assert!(
            chess::parse(malformed, Options::default()).is_err(),
            "{malformed}"
        );
    }
}

#[test]
fn standard_moves_cover_castling_pins_promotions_and_terminal_positions() {
    let options = Options::default();
    assert_eq!(
        chess::moves(chess::INITIAL_FEN, options)
            .unwrap()
            .moves
            .len(),
        20
    );
    let castles = chess::moves("r3k2r/8/8/8/8/5r2/8/R3K2R w KQkq - 0 1", options).unwrap();
    assert!(castles.moves.contains(&"e1c1".into()));
    assert!(!castles.moves.contains(&"e1g1".into()));
    let pin = chess::moves("7k/8/8/r4pPK/8/8/8/8 w - f6 0 1", options).unwrap();
    assert!(!pin.moves.contains(&"g5f6".into()));
    let promotion = chess::moves("7k/P7/8/8/8/8/8/K7 w - - 0 1", options).unwrap();
    for suffix in ['b', 'n', 'q', 'r'] {
        assert!(promotion.moves.contains(&format!("a7a8{suffix}")));
    }
    let mate = chess::moves("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1", options).unwrap();
    assert!(mate.check && mate.checkmate && !mate.stalemate);
    let stalemate = chess::moves("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", options).unwrap();
    assert!(!stalemate.check && !stalemate.checkmate && stalemate.stalemate);
    assert!(chess::apply(chess::INITIAL_FEN, &["e2e5".into()], options).is_err());
}

#[test]
fn pgn_preserves_spans_and_replays_variations_from_the_undone_ply() {
    let input = "[Event \"Q\\\" E\\\\ X\"]\n[Result \"*\"]\n\n1. e4! {main} (1. d4 d5 (1... Nf6)) e5 $1 ;note\n2. Nf3 *";
    let options = pgn::Options {
        legal_replay: true,
        ..pgn::Options::default()
    };
    let record = pgn::parse(input, options).unwrap();
    let game = &record.games[0];
    assert_eq!(game.tags[0].value, "Q\" E\\ X");
    assert_eq!(game.lines.len(), 3);
    assert_eq!(
        game.lines[2].parent,
        Some(pgn::Parent {
            line: 1,
            move_index: 1
        })
    );
    let alt = &game.lines[2].events[1];
    assert!(
        matches!(alt,pgn::Event::Move{san,uci:Some(uci),span} if san=="Nf6" && uci=="g8f6" && &input[span.start..span.end]=="Nf6")
    );
    let text = pgn::format(&record, options).unwrap();
    let canonical = pgn::parse(&text, options).unwrap();
    assert_eq!(pgn::format(&canonical, options).unwrap(), text);
    assert!(pgn::parse("1. e5 *", options).is_err());
    assert!(pgn::parse("1. e5 *", pgn::Options::default()).is_ok());
    assert!(pgn::parse("1. Nh9 *", pgn::Options::default()).is_err());
    assert!(pgn::parse("[Result \"1-0\"] 1. e4 *", options).is_err());
    assert!(pgn::parse("% hidden\n1. e4 *", options).is_err());
}

#[test]
fn latin_and_sudoku_report_coordinate_conflicts_and_partition_errors() {
    let options = Options::default();
    let solved = (0..81)
        .map(|i| (i / 9 * 3 + i / 27 + i % 9) % 9 + 1)
        .collect::<Vec<_>>();
    let full = grids::Grid {
        size: 9,
        cells: solved.clone(),
    };
    assert_eq!(
        grids::validate(&full, Some(&grids::Layout::Standard9x9), options)
            .unwrap()
            .status,
        grids::Status::Complete
    );
    let mut partial = solved;
    partial[0] = 0;
    partial[1] = -4;
    partial[2] = partial[3];
    let report = grids::validate(
        &grids::Grid {
            size: 9,
            cells: partial,
        },
        Some(&grids::Layout::Standard9x9),
        options,
    )
    .unwrap();
    assert_eq!(report.empty_cells, 1);
    assert!(matches!(
        report.issues[0],
        grids::Issue::OutOfRange {
            cell: grids::Cell { row: 0, column: 1 },
            value: -4
        }
    ));
    let grid = grids::Grid {
        size: 2,
        cells: vec![1, 2, 2, 1],
    };
    let irregular = grids::Layout::Explicit {
        regions: vec![grids::Region(vec![0, 2]), grids::Region(vec![1, 3])],
    };
    assert_eq!(
        grids::validate(&grid, Some(&irregular), options)
            .unwrap()
            .status,
        grids::Status::Complete
    );
    let bad = grids::Layout::Explicit {
        regions: vec![grids::Region(vec![0, 2]), grids::Region(vec![0, 3])],
    };
    assert!(grids::validate(&grid, Some(&bad), options).is_err());
    assert_eq!(
        grids::validate(
            &grids::Grid {
                size: 64,
                cells: vec![0; 4096]
            },
            None,
            options
        )
        .unwrap()
        .empty_cells,
        4096
    );
}

fn check_nonogram(cells: Vec<nonogram::Cell>, clues: Vec<u16>) {
    use nonogram::Cell::{Empty, Filled, Unknown};
    let length = cells.len();
    let mut solutions = Vec::new();
    for candidate in 0..1u32 << length {
        let constructed = (0..length)
            .map(|i| {
                if candidate & (1 << i) == 0 {
                    Empty
                } else {
                    Filled
                }
            })
            .collect::<Vec<_>>();
        if cells
            .iter()
            .zip(&constructed)
            .any(|(&expected, &actual)| expected != Unknown && expected != actual)
        {
            continue;
        }
        let runs = constructed
            .split(|&cell| cell == Empty)
            .filter(|run| !run.is_empty())
            .map(|run| run.len() as u16)
            .collect::<Vec<_>>();
        if runs == clues {
            solutions.push(constructed);
        }
    }
    let report = nonogram::solve(
        &nonogram::Line { cells, clues },
        nonogram::Options::default(),
    )
    .unwrap();
    assert_eq!(report.solution_count, solutions.len() as u128);
    if let Some(first) = solutions.first() {
        for i in 0..length {
            let forced = if solutions.iter().all(|line| line[i] == first[i]) {
                first[i]
            } else {
                Unknown
            };
            assert_eq!(report.cells[i], forced);
        }
    } else {
        assert!(matches!(report.status, nonogram::Status::NoSolution));
    }
}

#[test]
fn nonogram_matches_brute_force_and_bounds_listing_and_overflow() {
    use nonogram::Cell::{Empty, Filled, Unknown};
    check_nonogram(vec![Unknown; 16], vec![3, 1, 2]);
    check_nonogram(
        vec![Empty, Filled, Unknown, Unknown, Empty, Unknown],
        vec![2, 1],
    );
    check_nonogram(vec![Filled; 6], vec![2, 1]);
    check_nonogram(Vec::new(), Vec::new());
    let listing = nonogram::solve(
        &nonogram::Line {
            cells: vec![Unknown; 4],
            clues: vec![1],
        },
        nonogram::Options {
            enumerate: Some(1),
            max_work: None,
        },
    )
    .unwrap()
    .listing
    .unwrap();
    assert_eq!(listing.lines, ["...#"]);
    assert!(!listing.complete);
    assert_eq!(
        nonogram::solve(
            &nonogram::Line {
                cells: vec![Unknown; 256],
                clues: vec![1; 64]
            },
            nonogram::Options::default()
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
}

#[test]
fn shuffle_records_every_draw_and_perfect_faro_restores_a_standard_deck() {
    let options = Options::default();
    let first = cards::shuffle(
        &cards::Deck::Standard52,
        &cards::Method::Permutation {
            indices: (0..52).collect(),
            inverse: false,
        },
        options,
    )
    .unwrap()
    .cards;
    assert_eq!((&first[0][..], &first[51][..]), ("AC", "KS"));
    let mut source = first.clone();
    for _ in 0..8 {
        source = cards::shuffle(
            &cards::Deck::Ids { cards: source },
            &cards::Method::FaroOut,
            options,
        )
        .unwrap()
        .cards;
    }
    assert_eq!(first, source);
    let deck = cards::Deck::Ids {
        cards: ["A", "B", "C"].map(str::to_owned).into(),
    };
    let method = cards::Method::FisherYates {
        words: cards::Words::Supplied {
            values: vec![u32::MAX, 1, 0],
        },
        max_draws: Some(3),
    };
    let shuffled = cards::shuffle(&deck, &method, options).unwrap();
    assert_eq!(shuffled.cards, ["C", "A", "B"]);
    assert_eq!(shuffled.consumed_words, [u32::MAX, 1, 0]);
    let seeded = cards::Method::FisherYates {
        words: cards::Words::Mt19937 { seed: 5489 },
        max_draws: Some(16),
    };
    assert_eq!(
        cards::shuffle(&deck, &seeded, options)
            .unwrap()
            .consumed_words,
        [3_499_211_612, 581_869_302]
    );
    assert!(cards::shuffle(&deck, &cards::Method::FaroIn, options).is_err());
}

#[test]
fn pgn_setup_and_boundaries_are_explicit() {
    let setup = "[SetUp \"1\"] [FEN \"7k/8/8/8/8/8/8/K7 b - - 0 5\"] 5... Kg7 *";
    let replay = pgn::Options {
        legal_replay: true,
        ..pgn::Options::default()
    };
    assert!(pgn::parse(setup, replay).is_ok());
    assert!(pgn::parse(&setup.replace("5...", "1."), replay).is_err());
    assert!(pgn::parse("[Event \"one\"] [Event \"two\"] *", replay).is_err());
    let imported = pgn::parse(
        "[Event \"one\"] [Event \"two\"] *",
        pgn::Options {
            strict: false,
            ..replay
        },
    )
    .unwrap();
    assert_eq!(imported.games[0].tags.len(), 2);
    assert_eq!(
        pgn::parse(
            "1. e4 (1. d4) *",
            pgn::Options {
                max_depth: Some(0),
                ..replay
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
    let at_limit = format!("{}*", " ".repeat((1 << 20) - 1));
    assert_eq!(
        pgn::parse(&at_limit, replay).unwrap().games[0]
            .result_span
            .start,
        (1 << 20) - 1
    );
    assert_eq!(
        pgn::parse(&(at_limit + " "), replay).unwrap_err().code,
        ErrorCode::ResourceLimit
    );
}

fn check_permutation(cards: &[String], indices: &mut [u16], at: usize) {
    if at == indices.len() {
        let options = Options::default();
        let deck = cards::Deck::Ids {
            cards: cards.to_vec(),
        };
        let shuffled = cards::shuffle(
            &deck,
            &cards::Method::Permutation {
                indices: indices.to_vec(),
                inverse: false,
            },
            options,
        )
        .unwrap();
        let restored = cards::shuffle(
            &cards::Deck::Ids {
                cards: shuffled.cards,
            },
            &cards::Method::Permutation {
                indices: indices.to_vec(),
                inverse: true,
            },
            options,
        )
        .unwrap();
        assert_eq!(restored.cards, cards);
        return;
    }
    for next in at..indices.len() {
        indices.swap(at, next);
        check_permutation(cards, indices, at + 1);
        indices.swap(at, next);
    }
}

#[test]
fn deck_inverse_is_exact_for_every_small_permutation() {
    for size in 0..=6 {
        let source = (0..size).map(|id| id.to_string()).collect::<Vec<_>>();
        check_permutation(&source, &mut (0..size).collect::<Vec<u16>>(), 0);
    }
}
