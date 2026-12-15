//! The FTS5 port (`fts_tokens::fts_tokens`, `rank::fts5_bm25`) against a real FTS5 table built as the fork builds
//! `nodes_fts`: the same token streams (text and position, every column of every row; one sweep puts every code
//! point of the planes SQLite's tables describe through the tokenizer, and samples the rest), the same matched rows
//! and the same bm25 values (bit for bit on arm64, else within 1e-9) for the fork's `"term"* OR ...` queries over
//! a seeded random corpus. R4 of the design note (a query term with no tokens) is probed here too.

mod scoring;
pub(crate) use scoring::*;
mod tokenization;
pub(crate) use tokenization::*;

use ::search_query::fts_phrases;
use ::search_bm25::fts5_bm25;
use ::search_bm25::phrase_column_instances;
use ::search_corpus_api::Fts5CorpusStats;
use ::search_bm25::Fts5PhraseInRow;
use ::search_bm25::FORK_BM25_WEIGHTS;
use ::fts_tokens::fts_tokens;
use ::fts_tokens::FtsToken;

use super::fts5_oracle_corpus::{random_queries, random_rows, FIXED_QUERIES};
use super::fts5_oracle_table::{OracleRow, OracleTable, COLUMNS};

/// Each column of `row` through the port's tokenizer (NULL has no tokens).
fn port_tokens(row: &OracleRow) -> Vec<Vec<FtsToken>> {
    row.iter()
        .map(|c| c.as_deref().map(fts_tokens).unwrap_or_default())
        .collect()
}

/// Assert the port tokenizes every column of every row to exactly what FTS5 indexed.
fn assert_token_streams_match(rows: &[OracleRow], table: &OracleTable) {
    let sqlite = table.tokens();
    let version = table.sqlite_version();
    for (i, row) in rows.iter().enumerate() {
        let rowid = i as i64 + 1;
        let theirs = sqlite
            .get(&rowid)
            .cloned()
            .unwrap_or_else(|| vec![Vec::new(); 5]);
        for (c, ours) in port_tokens(row).iter().enumerate() {
            let ours: Vec<&[u8]> = ours.iter().map(|t| t.text.as_bytes()).collect();
            let theirs: Vec<&[u8]> = theirs[c].iter().map(Vec::as_slice).collect();
            if ours != theirs {
                let at = ours
                    .iter()
                    .zip(&theirs)
                    .position(|(a, b)| a != b)
                    .unwrap_or(ours.len().min(theirs.len()));
                panic!(
                    "row {rowid} column {}: {} port tokens, {} FTS5 tokens; first difference at position {at}: \
                     port {:?}, FTS5 {:?} (sqlite3 {version})",
                    COLUMNS[c],
                    ours.len(),
                    theirs.len(),
                    ours.get(at).map(|t| String::from_utf8_lossy(t).into_owned()),
                    theirs.get(at).map(|t| String::from_utf8_lossy(t).into_owned()),
                );
            }
        }
    }
}

/// The rows the port matches for the fork's query `terms` and their bm25, sorted by rowid, computed from the
/// port's tokens and corpus statistics only.
fn port_bm25(tokens: &[Vec<Vec<FtsToken>>], terms: &[String]) -> Vec<(i64, f64)> {
    let corpus = Fts5CorpusStats {
        rows: tokens.len() as i64,
        tokens: tokens.iter().flatten().map(|c| c.len() as i64).sum(),
    };
    let phrases: Vec<Vec<FtsToken>> = terms.iter().map(|t| fts_tokens(t)).collect();
    let instances: Vec<Vec<Vec<u32>>> = tokens
        .iter()
        .map(|cols| {
            phrases
                .iter()
                .map(|p| phrase_column_instances(cols, p, true))
                .collect()
        })
        .collect();
    let hits = |row: &Vec<Vec<u32>>, p: usize| row[p].iter().any(|&n| n > 0);
    let rows_matching: Vec<i64> = (0..phrases.len())
        .map(|p| instances.iter().filter(|row| hits(row, p)).count() as i64)
        .collect();
    let mut out = Vec::new();
    for (i, row) in instances.iter().enumerate() {
        if !(0..phrases.len()).any(|p| hits(row, p)) {
            continue;
        }
        let in_row: Vec<Fts5PhraseInRow> = (0..phrases.len())
            .map(|p| Fts5PhraseInRow {
                rows_matching: rows_matching[p],
                column_instances: row[p].clone(),
            })
            .collect();
        let row_tokens: i64 = tokens[i].iter().map(|c| c.len() as i64).sum();
        out.push((
            i as i64 + 1,
            fts5_bm25(&corpus, &in_row, row_tokens, &FORK_BM25_WEIGHTS),
        ));
    }
    out
}

/// The fork's FTS5 MATCH expression for `terms` (queries.ts searchNodesFTS).
fn match_expr(terms: &[String]) -> String {
    terms
        .iter()
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn row(id: &str, name: &str, docstring: Option<&str>) -> OracleRow {
    [
        Some(id.into()),
        Some(name.into()),
        Some(name.into()),
        docstring.map(Into::into),
        None,
    ]
}
