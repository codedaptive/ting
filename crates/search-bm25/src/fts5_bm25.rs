//! `fts5_bm25`: FTS5's bm25() for one row (fts5Bm25Function in fts5_aux.c), from corpus statistics instead of an
//! FTS5 table.

use super::fts5_corpus_stats::Fts5CorpusStats;
use super::fts5_idf::fts5_idf;
use super::fts5_phrase_in_row::Fts5PhraseInRow;

/// The value `bm25(table, weights...)` returns for a row of `row_tokens` tokens (all columns) against a query of
/// `phrases`, in the query's phrase order. k1 1.2, b 0.75; a phrase's frequency is its instances weighted by
/// column (`weights[c]`, 1.0 for a column past the end of `weights`, as SQLite does for missing arguments).
///
/// The sign is FTS5's: zero or negative, more negative is better. The fork orders rows by it ascending and keeps
/// `abs()` of it as the row's score (searchNodesFTS); a caller does the same, this function does not.
///
/// The arithmetic runs in SQLite's order (weights added one instance at a time, column by column, phrases summed
/// in order) and fuses the two multiply-adds the C compiler fuses on arm64 (`c_mul_add`), so on arm64 the result
/// is the double SQLite computes: crates/tessera/tests/validation/tools/search_fts5_oracle.rs compares the bits there, and to 1e-9 elsewhere.
pub fn fts5_bm25(
    corpus: &Fts5CorpusStats,
    phrases: &[Fts5PhraseInRow],
    row_tokens: i64,
    weights: &[f64],
) -> f64 {
    const K1: f64 = 1.2;
    const B: f64 = 0.75;
    let avgdl = corpus.tokens as f64 / corpus.rows as f64;
    let d = row_tokens as f64;
    let mut score = 0.0;
    for phrase in phrases {
        let mut freq = 0.0;
        for (column, &count) in phrase.column_instances.iter().enumerate() {
            let w = weights.get(column).copied().unwrap_or(1.0);
            for _ in 0..count {
                freq += w;
            }
        }
        let idf = fts5_idf(corpus.rows, phrase.rows_matching);
        let saturation = c_mul_add(K1, 1.0 - B + B * d / avgdl, freq);
        score = c_mul_add(idf, (freq * (K1 + 1.0)) / saturation, score);
    }
    -1.0 * score
}

/// `a * b + c` as SQLite's C build evaluates it. Clang and GCC contract a multiply feeding an add into one fused
/// multiply-add by default where the target has the instruction, which arm64 always does; measured against the
/// linked SQLite on arm64, the unfused form differs from FTS5 in the last bit. Elsewhere the default x86-64 target
/// has no FMA instruction, so the C code rounds twice and so does this.
fn c_mul_add(a: f64, b: f64, c: f64) -> f64 {
    if cfg!(target_arch = "aarch64") {
        a.mul_add(b, c)
    } else {
        a * b + c
    }
}
