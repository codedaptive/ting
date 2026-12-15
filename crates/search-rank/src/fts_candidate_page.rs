//! `fts_candidate_page`: the fork's `searchNodesFTS` (queries.ts:2140-2218), on the search sidecar and the store.

use std::collections::BTreeSet;

use ::fts_tokens::fts_tokens;
use ::fts_tokens::FtsToken;
use ::shared_model::Node;
use graph_api::NodeReads;
use search_bm25::fts5_bm25;
use search_bm25::phrase_column_instances;
use search_bm25::Fts5PhraseInRow;
use search_bm25::FORK_BM25_WEIGHTS;
use search_catalog::Candidate;
use search_catalog::CandidateFilters;
use search_catalog::NodeCatalog;
use search_query::fts_phrases;
use search_corpus_api::CorpusRead;

/// The rows FTS5 returns for the fork's `"term"* OR "term"* ...` query over `text`, with `|bm25(nodes_fts, 0, 20,
/// 5, 1, 2)|` as each one's score.
///
/// The phrases are `fts_phrases(text)`, each tokenized as FTS5 does (`fts_tokens`), its last token a prefix; none
/// means no FTS query (empty). A phrase whose text has no tokens (`->`) matches nothing and adds nothing, as FTS5
/// does (the oracle's R4 probe). The sidecar offers the nodes holding every token of a phrase
/// (`CorpusRead::phrase_matches`), and `layer_ids` (an overlay's own nodes, which the sidecar never indexed) are
/// offered beside them, so both are matched, filtered, scored and cut together; each offered node is read from the store (`nodes_by_ids`; one the store no
/// longer has is dropped) and its five columns tokenized again, which settles adjacency per column and gives the
/// instance counts. Every node holding at least one phrase is a match; a phrase's match count, the sidecar's corpus
/// totals and the node's token count give FTS5's bm25 exactly (`fts5_bm25`).
///
/// Ordered by bm25 (most negative first), then row order (the catalog's); then `filters`, then `offset`, then at
/// most `take()`, the caller's page size (queries.ts:2204-2208), asked only after every read so a page size
/// that would overflow is never computed for a text with no phrases; `None` gives an empty page. A node the
/// catalog does not hold (written after the catalog's revision) is left out.
pub(crate) fn fts_candidate_page(
    store: &dyn NodeReads,
    catalog: &NodeCatalog,
    reader: &mut dyn CorpusRead,
    text: &str,
    layer_ids: &[String],
    filters: &CandidateFilters,
    take: impl FnOnce() -> Option<usize>,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    let phrases: Vec<Vec<FtsToken>> = fts_phrases(text)
        .iter()
        .map(|term| fts_tokens(term))
        .collect();
    if phrases.is_empty() {
        return Ok(Vec::new());
    }
    let mut offered: BTreeSet<String> = BTreeSet::new();
    for phrase in phrases.iter().filter(|p| !p.is_empty()) {
        let tokens: Vec<String> = phrase.iter().map(|t| t.text.clone()).collect();
        offered.extend(reader.phrase_matches(&tokens, true)?.ids);
    }
    offered.extend(layer_ids.iter().cloned());
    let ids: Vec<&str> = offered.iter().map(String::as_str).collect();
    let nodes = store
        .nodes_by_ids(&ids)
        .map_err(|err| format!("search: reading FTS candidates: {err}"))?;
    let matched: Vec<(Node, Vec<Vec<u32>>, i64)> = nodes
        .into_iter()
        .filter_map(|node| {
            let columns = search_bm25::node_fts_columns(&node);
            let instances: Vec<Vec<u32>> = phrases
                .iter()
                .map(|p| phrase_column_instances(&columns, p, true))
                .collect();
            let hit = instances.iter().flatten().any(|&n| n > 0);
            let tokens = columns.iter().map(|c| c.len() as i64).sum();
            hit.then_some((node, instances, tokens))
        })
        .collect();
    let rows_matching: Vec<i64> = (0..phrases.len())
        .map(|p| {
            let in_row = |m: &&(Node, Vec<Vec<u32>>, i64)| m.1[p].iter().any(|&n| n > 0);
            matched.iter().filter(in_row).count() as i64
        })
        .collect();
    let corpus = reader.corpus_stats()?;
    let mut scored: Vec<(f64, i64, String)> = Vec::new();
    for (node, instances, tokens) in matched {
        let Some(row_id) = catalog.row_id(&node.id) else {
            continue;
        };
        if !filters.admits(node.kind, node.language, &node.name, &node.file_path) {
            continue;
        }
        let in_row: Vec<Fts5PhraseInRow> = instances
            .into_iter()
            .zip(&rows_matching)
            .map(|(column_instances, &rows_matching)| Fts5PhraseInRow {
                rows_matching,
                column_instances,
            })
            .collect();
        let bm25 = fts5_bm25(&corpus, &in_row, tokens, &FORK_BM25_WEIGHTS);
        scored.push((bm25, row_id, node.id));
    }
    scored.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let Some(take) = take() else {
        return Ok(Vec::new());
    };
    Ok(scored
        .into_iter()
        .skip(offset)
        .take(take)
        .map(|(bm25, _, id)| Candidate {
            id,
            score: bm25.abs(),
        })
        .collect())
}
