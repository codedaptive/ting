//! `fts5_bm25`. Expected values worked out by hand from SQLite's formula; the SQLite oracle over a random corpus is
//! crates/tessera/tests/validation/tools/search_fts5_oracle.rs.

use search_bm25::fts5_bm25;
use search_corpus_api::Fts5CorpusStats;
use search_bm25::Fts5PhraseInRow;
use search_bm25::FORK_BM25_WEIGHTS;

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
fn columns() {
    let mut row = search_rows::node("one", "two", "three");
    let columns = search_bm25::node_fts_columns(&row);
    assert_eq!(columns, ["one", "two", "three::two", "", ""].map(fts_tokens::fts_tokens));
    row.docstring = Some("four".into());
    row.signature = Some("five".into());
    assert_eq!(search_bm25::node_fts_columns(&row),
        ["one", "two", "three::two", "four", "five"].map(fts_tokens::fts_tokens));
}

#[test]
fn frequency() {
    use search_bm25::fts5_idf;
    close(fts5_idf(10, 0), 21.0_f64.ln());
    close(fts5_idf(10, 4), (6.5_f64 / 4.5).ln());
    close(fts5_idf(10, 5), 1e-6);
    close(fts5_idf(10, 10), 1e-6);
}
