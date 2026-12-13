//! `filter_only_candidates`: the fork's `searchAllByFilters` (queries.ts:1954-1976), over the node catalog.

use super::candidate::Candidate;
use super::candidate::CandidateFilters;
use super::node_catalog::NodeCatalog;

/// The candidates of a query that is only filters (`kind:function lang:rust`): every node `filters` admits, ordered
/// by name in byte order (SQLite's BINARY `ORDER BY name`, read off `idx_nodes_name`, so equal names in row order),
/// after skipping `offset`, at most `limit` (the caller passes the fork's `limit * 5`), each scored 1.
pub fn filter_only_candidates(
    catalog: &NodeCatalog,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Vec<Candidate> {
    catalog
        .names
        .iter()
        .flat_map(|name| catalog.by_name[name].iter().map(|&at| &catalog.rows[at]))
        .filter(|row| filters.admits(row.kind, row.language, &row.name, &row.file_path))
        .skip(offset)
        .take(limit)
        .map(|row| Candidate {
            id: row.id.clone(),
            score: 1.0,
        })
        .collect()
}
