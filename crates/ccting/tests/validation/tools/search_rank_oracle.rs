// codechi:test rit
//! The candidate sources of `search_nodes` against SQLite itself: the oracle's seeded random corpus written to a real

use std::collections::HashMap;

use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::query::fts_phrases;
use ::search::search::rank::fts_candidates;
use ::search::search::rank::like_candidates;
use ::search::search::rank::CandidateFilters;

use super::fts5_oracle_corpus::{random_queries, random_rows, FIXED_QUERIES};
use super::fts5_oracle_table::{OracleRow, OracleTable};
use super::search_index::{sym, SearchIndex};

/// The oracle row as a node: its kind from the id's prefix, its file from a `file:` id or one of 20 files.
fn as_node(i: usize, row: &OracleRow) -> Node {
    let id = row[0].clone().unwrap();
    let (kind, file) = match id.split_once(':') {
        Some(("file", path)) => (NodeKind::File, path.to_string()),
        Some((kind, _)) => (
            kind.parse().unwrap_or(NodeKind::Function),
            format!("src/f{}.ts", i % 20),
        ),
        None => (NodeKind::Function, "src/x.ts".to_string()),
    };
    let mut node = sym(
        &id,
        kind,
        row[1].as_deref().unwrap(),
        row[2].as_deref().unwrap(),
        &file,
    );
    node.docstring = row[3].clone();
    node.signature = row[4].clone();
    node
}

/// The corpus as an index with a sidecar, the same rows in an FTS5 table, and the queries.
fn setup(label: &str) -> (SearchIndex, OracleTable, Vec<String>, Vec<Node>) {
    let rows = random_rows(0x5EED_F75, 400);
    let nodes: Vec<Node> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| as_node(i, r))
        .collect();
    let mut index = SearchIndex::new(label, &nodes, true);
    index.catalog.refresh(&index.store).unwrap();
    let stored: Vec<String> = index
        .store
        .node_catalog_after(0, 10_000)
        .unwrap()
        .into_iter()
        .map(|c| c.id)
        .collect();
    let listed: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    assert_eq!(
        stored, listed,
        "the store kept the list order, so FTS5's rowids are the store's row order"
    );
    let queries = FIXED_QUERIES
        .iter()
        .map(|q| q.to_string())
        .chain(random_queries(0x0AC1E, &rows, 100))
        .collect();
    (index, OracleTable::new(&rows), queries, nodes)
}

fn answer_key(node: &Node) -> impl Ord + '_ {
    (
        &node.file_path,
        node.start_line,
        &node.name,
        node.kind,
        &node.qualified_name,
        node.start_column,
        node.end_line,
        node.end_column,
        node.language,
    )
}

#[test]
fn rit_fts_candidates_are_fts5s_rows_in_its_order_with_its_scores() {
    // 136 queries at two pages each, and every run reads its candidates from the store and tokenizes their five
    // columns again, as `fts_candidates` must for exact bm25.
    let (mut index, table, queries, nodes) = setup("oracle-fts");
    let nodes_by_id: HashMap<&str, &Node> = nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    let version = table.sqlite_version();
    let (mut compared, mut rows, mut ties) = (0, 0, 0);
    for query in &queries {
        for (limit, offset) in [(10, 0), (30, 7)] {
            let filters = CandidateFilters::default();
            let reader = index.reader.as_mut().unwrap();
            let ours = fts_candidates(
                &index.store,
                &index.catalog,
                reader,
                query,
                &filters,
                limit,
                offset,
            )
            .unwrap();
            let terms = fts_phrases(query);
            if terms.is_empty() {
                assert!(ours.is_empty(), "{query:?}: no FTS query, no rows");
                continue;
            }
            let expr = terms
                .iter()
                .map(|t| format!("\"{t}\"*"))
                .collect::<Vec<_>>()
                .join(" OR ");
            let mut theirs = table
                .fork_fts(&expr, 10_000, 0)
                .unwrap_or_else(|e| panic!("FTS5 (sqlite3 {version}) rejected {expr:?}: {e}"));
            for tied in theirs.chunk_by_mut(|a, b| a.1.to_bits() == b.1.to_bits()) {
                tied.sort_by(|a, b| answer_key(nodes_by_id[a.0.as_str()]).cmp(&answer_key(nodes_by_id[b.0.as_str()])));
            }
            let theirs: Vec<_> = theirs.into_iter().skip(offset).take((limit * 5).max(100)).collect();
            let ids = |rows: &[(String, f64)]| rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>();
            let ours: Vec<(String, f64)> = ours.into_iter().map(|c| (c.id, c.score)).collect();
            assert_eq!(
                ids(&ours),
                ids(&theirs),
                "{query:?} ({expr}) limit {limit} offset {offset} (sqlite3 {version})"
            );
            for ((id, mine), (_, bm25)) in ours.iter().zip(&theirs) {
                assert!(
                    (mine - bm25.abs()).abs() <= 1e-9,
                    "{query:?} row {id}: {mine} vs {bm25} (sqlite3 {version})"
                );
            }
            compared += 1;
            rows += theirs.len();
            ties += theirs.windows(2).filter(|w| w[0].1 == w[1].1).count();
        }
    }
    // Guard against a corpus or query set that stops exercising anything, the tie order included.
    assert!(compared >= 200, "only {compared} FTS comparisons (sqlite3 {version})");
    assert!(
        rows >= 2000 && ties >= 100,
        "only {rows} rows and {ties} ties compared (sqlite3 {version})"
    );
}

#[test]
fn like_candidates_are_sqlites_like_rows_in_its_order() {
    let (index, table, mut queries, nodes) = setup("oracle-like");
    let nodes_by_id: HashMap<&str, &Node> = nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    let version = table.sqlite_version();
    queries.extend(["a_b", "50%", "get", "USER", "é", "ab", "_", "%x", "Ab"].map(String::from));
    let (mut compared, mut rows) = (0, 0);
    for query in queries.iter().filter(|q| q.encode_utf16().count() >= 2) {
        let ours = like_candidates(&index.catalog, query, &CandidateFilters::default(), 20, 3, &|ids| {
            index.store.nodes_by_ids(ids).map_err(|err| err.to_string())
        }).unwrap();
        let ours: Vec<(String, f64)> = ours.into_iter().map(|c| (c.id, c.score)).collect();
        let mut theirs = table.fork_like(query, 10_000, 0);
        for tied in theirs.chunk_by_mut(|a, b| {
            a.1.to_bits() == b.1.to_bits()
                && nodes_by_id[a.0.as_str()].name.chars().count() == nodes_by_id[b.0.as_str()].name.chars().count()
        }) {
            tied.sort_by(|a, b| answer_key(nodes_by_id[a.0.as_str()]).cmp(&answer_key(nodes_by_id[b.0.as_str()])));
        }
        let theirs: Vec<_> = theirs.into_iter().skip(3).take(20).collect();
        assert_eq!(ours, theirs, "{query:?} (sqlite3 {version})");
        compared += 1;
        rows += theirs.len();
    }
    assert!(
        compared >= 80 && rows >= 500,
        "only {compared} LIKE comparisons, {rows} rows (sqlite3 {version})"
    );
}
