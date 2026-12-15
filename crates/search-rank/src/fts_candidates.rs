//! `fts_candidates`: the fork's `searchNodesFTS` (queries.ts:2140-2218), on the search sidecar and the store.

use super::fts_candidate_page::fts_candidate_page;
use graph_api::NodeReads;
use search_catalog::Candidate;
use search_catalog::CandidateFilters;
use search_catalog::NodeCatalog;
use search_corpus_api::CorpusRead;

/// The rows FTS5 returns for the fork's `"term"* OR "term"* ...` query over `text`, with `|bm25(nodes_fts, 0, 20,
/// 5, 1, 2)|` as each one's score.
///
/// The phrases are `fts_phrases(text)`, each tokenized as FTS5 does (`fts_tokens`), its last token a prefix; none
/// means no FTS query (empty). A phrase whose text has no tokens (`->`) matches nothing and adds nothing, as FTS5
/// does (the oracle's R4 probe). The sidecar offers the nodes holding every token of a phrase
/// (`CorpusRead::phrase_matches`); each offered node is read from the store (`nodes_by_ids`; one the store no
/// longer has is dropped) and its five columns tokenized again, which settles adjacency per column and gives the
/// instance counts. Every node holding at least one phrase is a match; a phrase's match count, the sidecar's corpus
/// totals and the node's token count give FTS5's bm25 exactly (`fts5_bm25`).
///
/// Ordered by bm25 (most negative first), then row order (the catalog's); then `filters`, then `offset`, then at
/// most `max(limit * 5, 100)`, the fork's over-fetch for the rescoring. A node the catalog does not hold (written
/// after the catalog's revision) is left out.
pub fn fts_candidates(
    store: &dyn NodeReads,
    catalog: &NodeCatalog,
    reader: &mut dyn CorpusRead,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    fts_candidate_page(
        store,
        catalog,
        reader,
        text,
        &[],
        filters,
        || Some((limit * 5).max(100)),
        offset,
    )
}
