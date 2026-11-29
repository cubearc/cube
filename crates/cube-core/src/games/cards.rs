//! Exact card permutations with explicit randomness.
use super::{MIB, Options, Result, limit};
use crate::{
    formal_work::{Stop, Work, check_bytes, parameter, resource},
    numbers::streams::{PrngRequest, Source, prng},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "profile", rename_all = "snake_case", deny_unknown_fields)]
pub enum Deck {
    Ids {
        #[schemars(length(max = 256))]
        cards: Vec<String>,
    },
    Standard52,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "profile", rename_all = "snake_case", deny_unknown_fields)]
pub enum Words {
    Supplied {
        #[schemars(length(max = 65536))]
        values: Vec<u32>,
    },
    #[serde(rename = "mt19937ar_2002")]
    Mt19937 {
        seed: u32,
    },
    Xorshift32 {
        seed: u32,
    },
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(tag = "profile", rename_all = "snake_case", deny_unknown_fields)]
pub enum Method {
    Permutation {
        #[schemars(length(max = 256))]
        indices: Vec<u16>,
        #[serde(default)]
        inverse: bool,
    },
    FaroIn,
    FaroOut,
    FisherYates {
        words: Words,
        #[schemars(range(max = 65536))]
        max_draws: Option<usize>,
    },
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Report {
    pub cards: Vec<String>,
    pub indices: Vec<usize>,
    pub consumed_words: Vec<u32>,
}

fn source_deck(deck: &Deck) -> Result<Vec<String>> {
    match deck {
        Deck::Standard52 => Ok(["C", "D", "H", "S"]
            .into_iter()
            .flat_map(|suit| {
                [
                    "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
                ]
                .into_iter()
                .map(move |rank| format!("{rank}{suit}"))
            })
            .collect()),
        Deck::Ids { cards } => {
            limit(cards.len(), 256, "deck exceeds 256 cards")?;
            if cards.iter().any(|id| id.len() > 1024) {
                return Err(resource("a card ID exceeds 1024 UTF-8 bytes"));
            }
            if cards.iter().collect::<BTreeSet<_>>().len() != cards.len() {
                return Err(parameter("card IDs must be distinct").parameter("deck"));
            }
            Ok(cards.clone())
        }
    }
}

fn permutation(indices: &[u16], size: usize, inverse: bool) -> Result<Vec<usize>> {
    if indices.len() != size {
        return Err(parameter("permutation must contain one index per card").parameter("indices"));
    }
    let mut seen = vec![false; size];
    let mut result = vec![0; size];
    for (position, &index) in indices.iter().enumerate() {
        let index = usize::from(index);
        let used = seen.get_mut(index).filter(|used| !**used).ok_or_else(|| {
            parameter("permutation index is repeated or outside the deck").parameter("indices")
        })?;
        *used = true;
        if inverse {
            result[index] = position;
        } else {
            result[position] = index;
        }
    }
    Ok(result)
}

fn fisher_yates(
    indices: &mut [usize],
    words: &Words,
    max_draws: Option<usize>,
    options: Options,
    work: &mut Work<'_>,
) -> Result<Vec<u32>> {
    let bound = max_draws.unwrap_or(65_536);
    limit(bound, 65_536, "shuffle draw limit exceeds 65536")?;
    let generated;
    let rng = match words {
        Words::Supplied { values } => {
            limit(values.len(), 65_536, "word stream exceeds 65536 draws")?;
            None
        }
        Words::Mt19937 { seed } => Some(Source::Mt19937 {
            seed: Some(*seed),
            state: None,
        }),
        Words::Xorshift32 { seed } => Some(Source::Xorshift32 {
            seed: Some(*seed),
            state: None,
        }),
    };
    let available = if let Some(source) = rng {
        // A finite explicit stream makes failure and consumption deterministic.
        let count = if indices.len() <= 1 {
            0
        } else {
            bound.min(options.max_work.unwrap_or(MIB))
        };
        let report = prng(&PrngRequest {
            source,
            count,
            max_work: options.max_work,
        })?;
        work.charge(report.work).map_err(Stop::error)?;
        generated = report.values;
        generated.as_slice()
    } else {
        let Words::Supplied { values } = words else {
            unreachable!()
        };
        values
    };
    let mut stream = available.iter().take(bound);
    let minimum = u64::from(matches!(words, Words::Xorshift32 { .. }));
    let mut consumed = Vec::new();
    for index in (1..indices.len()).rev() {
        let radix = index as u64 + 1;
        let exclusive = ((1u64 << 32) - minimum) / radix * radix;
        let chosen = loop {
            work.charge(1).map_err(Stop::error)?;
            let word = *stream
                .next()
                .ok_or_else(|| resource("shuffle draw budget or word stream exhausted"))?;
            consumed.push(word);
            let value = u64::from(word) - minimum;
            if value < exclusive {
                break (value % radix) as usize;
            }
        };
        indices.swap(index, chosen);
    }
    Ok(consumed)
}

/// Return the shuffled deck and the source index responsible for each output card.
pub fn shuffle(deck: &Deck, method: &Method, options: Options) -> Result<Report> {
    let source = source_deck(deck)?;
    let size = source.len();
    let mut cancelled = || false;
    let mut work = Work::new(options.max_work, MIB, &mut cancelled)?;
    work.charge(size * 4).map_err(Stop::error)?;
    let mut consumed_words = Vec::new();
    let indices = match method {
        Method::Permutation { indices, inverse } => permutation(indices, size, *inverse)?,
        Method::FaroIn | Method::FaroOut => {
            if !size.is_multiple_of(2) {
                return Err(
                    parameter("a perfect Faro shuffle requires an even deck").parameter("method")
                );
            }
            let second_first = matches!(method, Method::FaroIn);
            (0..size)
                .map(|i| {
                    i / 2
                        + if i.is_multiple_of(2) == second_first {
                            size / 2
                        } else {
                            0
                        }
                })
                .collect()
        }
        Method::FisherYates { words, max_draws } => {
            let mut indices = (0..size).collect::<Vec<_>>();
            consumed_words = fisher_yates(&mut indices, words, *max_draws, options, &mut work)?;
            indices
        }
    };
    let cards = indices.iter().map(|&i| source[i].clone()).collect();
    let report = Report {
        cards,
        indices,
        consumed_words,
    };
    check_bytes(&report, MIB)?;
    Ok(report)
}
