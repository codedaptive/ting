// codechi:test zut
use super::Fts5CorpusStats;
use ::store::SearchTotals;

#[test]
fn zut_search_totals_convert_to_saturating_corpus_counts() {
    for (documents, tokens, rows, expected_tokens) in [
        (3, 12, 3, 12),
        (0, 0, 0, 0),
        (u64::MAX, u64::MAX, i64::MAX, i64::MAX),
    ] {
        assert_eq!(
            Fts5CorpusStats::from(SearchTotals { documents, tokens }),
            Fts5CorpusStats {
                rows,
                tokens: expected_tokens,
            },
            "documents={documents}, tokens={tokens}"
        );
    }
}
