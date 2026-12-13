//! `MATCH_PARAMETERS`: the BM25 parameters the Kit builds its impacts with.

use corpus_kit::engine::BM25Parameters;

/// The Kit's score is unused (search-rank recomputes FTS5's bm25). Readers take match sets from `exhaustive_scan`,
/// which returns every posting whatever its impact, so any parameters work; `b` 0 and `k1` 1.2 are kept.
pub(super) const MATCH_PARAMETERS: BM25Parameters = BM25Parameters { k1: 1.2, b: 0.0 };
