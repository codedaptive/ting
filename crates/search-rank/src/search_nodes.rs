//! `search_nodes`: the fork's `searchNodes` (queries.ts:1777-1907) on the store, its node catalog and the search
//! sidecar.

use search_api::SearchResult;
use super::search_limit::SearchLimit;
use super::search_nodes_core::search_nodes_core;
use super::search_options::SearchOptions;
use graph_api::{CatalogReads, IndexLayer, NodeReads, SegmentVocabReads};
use search_catalog::NodeCatalog;
use search_corpus_api::CorpusRead;

/// Search the nodes for `query` as the fork does, in its order (design note section 1):
/// 1. bring `catalog` up to the store (`NodeCatalog::refresh`); parse the query (`parse_query`), its kinds and
///    languages joining the options'; answer nothing when the `path:`/`name:` filters can match no node;
/// 2. the first candidate source that finds anything: FTS for a non-empty text (`fts_candidates`; skipped without a
///    sidecar, which is the fork with FTS5 unavailable), filter-only for an empty one (`limit * 5` of them); then
///    LIKE for a text of 2+ UTF-16 units, then fuzzy for 3+;
/// 3. the exact-name supplement, when there are candidates and the query is not empty;
/// 4. the nodes read from the store (one the store no longer holds is dropped), the field filters again;
/// 5. when the query is not empty, each rescored (`search_score`, with the text, or the raw query when the text is
///    empty), sorted by score descending (stable) and cut to `limit`. An empty query keeps the filter-only order and
///    length, as the fork does.
///
/// Any failure inside the FTS source (the sidecar was discarded or cannot be read, or the store read of its
/// candidates failed) gives no FTS candidates, as the fork's caught FTS error does, and drops the reader from
/// `reader` so that the caller opens a new one; the error is not returned. Only a failed catalog refresh or a failed
/// read of the final hits is an error.
pub fn search_nodes(
    store: &(impl NodeReads + IndexLayer + CatalogReads),
    vocabulary: &dyn SegmentVocabReads,
    catalog: &mut NodeCatalog,
    reader: &mut Option<impl CorpusRead>,
    query: &str,
    options: &SearchOptions,
) -> Result<Vec<SearchResult>, String> {
    search_nodes_core(
        store,
        vocabulary,
        catalog,
        reader,
        query,
        options,
        SearchLimit::Count(options.limit),
    )
}
