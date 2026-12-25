use std::collections::BTreeSet;

use super::answer_key::answer_key;
use super::candidate::Candidate;
use super::candidate_filters::CandidateFilters;
use super::node_catalog::NodeCatalog;
use super::Fts5CorpusStats;
use super::ViewTotals;
use ::shared::Node;
use ::store::Store;
use crate::search::corpus::SearchReader;
use crate::search::query::fts_phrases;
use crate::search::rank::fts5_bm25;
use crate::search::rank::phrase_column_instances;
use crate::search::rank::Fts5PhraseInRow;
use crate::search::rank::FORK_BM25_WEIGHTS;
use ::fts_tokens::fts_tokens;
use ::fts_tokens::FtsToken;

pub(crate) fn fts_candidate_page(
    store: &Store,
    catalog: &NodeCatalog,
    reader: &mut SearchReader,
    text: &str,
    layer_ids: &[String],
    view_totals: ViewTotals,
    filters: &CandidateFilters,
    take: impl FnOnce() -> Option<usize>,
    offset: usize,
) -> Result<Vec<Candidate>, String> {
    let Some(corpus) = corpus(store, view_totals)? else {
        return Ok(Vec::new());
    };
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
            let columns = super::node_fts_columns(&node);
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
    let mut scored: Vec<(f64, Node)> = Vec::new();
    for (node, instances, tokens) in matched {
        if !catalog.by_id.contains_key(&node.id) {
            continue;
        }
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
        scored.push((bm25, node));
    }
    scored.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| answer_key(&a.1).cmp(&answer_key(&b.1)))
    });
    let Some(take) = take() else {
        return Ok(Vec::new());
    };
    Ok(scored
        .into_iter()
        .skip(offset)
        .take(take)
        .map(|(bm25, node)| Candidate {
            id: node.id,
            score: bm25.abs(),
        })
        .collect())
}

fn corpus(store: &Store, view_totals: ViewTotals) -> Result<Option<Fts5CorpusStats>, String> {
    match view_totals {
        ViewTotals::Store => super::view_corpus_stats(store),
        ViewTotals::Read(totals) => Ok(Some(totals)),
        ViewTotals::Unread => Ok(None),
    }
}
