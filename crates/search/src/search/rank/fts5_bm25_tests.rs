// codechi:test zit
//! `fts5_bm25`. Expected values worked out by hand from SQLite's formula; the SQLite oracle over a random corpus is
//! crates/tessera/tests/validation/tools/search_fts5_oracle.rs.

use crate::search::rank::fts5_bm25;
use crate::search::rank::Fts5CorpusStats;
use crate::search::rank::Fts5PhraseInRow;
use crate::search::rank::FORK_BM25_WEIGHTS;

fn close(have: f64, want: f64) {
    assert!((have - want).abs() < 1e-12, "{have} != {want}");
}

fn phrase(rows_matching: i64, column_instances: &[u32]) -> Fts5PhraseInRow {
    Fts5PhraseInRow {
        rows_matching,
        column_instances: column_instances.to_vec(),
    }
}

#[test]
fn one_name_hit_scores_with_the_name_weight_and_a_negative_sign() {
    // N 10, avgdl 5, the phrase in 2 rows, once in the name; idf ln(8.5/2.5), freq 20, D = avgdl.
    let corpus = Fts5CorpusStats {
        rows: 10,
        tokens: 50,
    };
    let got = fts5_bm25(
        &corpus,
        &[phrase(2, &[0, 1, 0, 0, 0])],
        5,
        &FORK_BM25_WEIGHTS,
    );
    close(got, -2.539911273177976);
}

#[test]
fn weights_add_per_instance_and_a_phrase_absent_from_the_row_adds_nothing() {
    // freq = 20 (name) + 5 + 5 (qualified_name twice) + 0 (id); D = 2 * avgdl.
    let corpus = Fts5CorpusStats {
        rows: 10,
        tokens: 50,
    };
    let phrases = [phrase(2, &[3, 1, 2, 0, 0]), phrase(4, &[0, 0, 0, 0, 0])];
    close(
        fts5_bm25(&corpus, &phrases, 10, &FORK_BM25_WEIGHTS),
        -2.5161737846436023,
    );
}

#[test]
fn a_phrase_in_most_rows_gets_the_clamped_idf_and_missing_weights_are_one() {
    let corpus = Fts5CorpusStats {
        rows: 10,
        tokens: 10,
    };
    close(fts5_bm25(&corpus, &[phrase(6, &[1])], 1, &[]), -1e-6);
}

#[test]
fn no_phrases_score_zero() {
    let corpus = Fts5CorpusStats { rows: 3, tokens: 9 };
    assert_eq!(fts5_bm25(&corpus, &[], 4, &FORK_BM25_WEIGHTS), 0.0);
}
