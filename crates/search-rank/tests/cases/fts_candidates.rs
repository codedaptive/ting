//! `fts_candidates`: the fork's FTS query over the sidecar and the store. Its bm25 values are checked against FTS5
//! itself in `crates/tessera/tests/validation/tools/search_rank_oracle.rs`; these pin the candidate rules.

use crate::fixture::RankIndex;
use search_rows::{ids, node, of_kind};
use ::shared_model::Node;
use ::shared_model::NodeKind;
use search_catalog::Candidate;
use search_catalog::CandidateFilters;
use search_catalog::NodeCatalog;
use search_query::FieldFilters;
use search_rank::fts_candidates;

fn fts(
    index: &mut RankIndex,
    text: &str,
    filters: &CandidateFilters,
    limit: usize,
    offset: usize,
) -> Vec<Candidate> {
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&index.store, &index.vocabulary).unwrap();
    let reader = index.reader.as_mut().expect("a sidecar");
    fts_candidates(&index.store, &catalog, reader, text, filters, limit, offset).unwrap()
}

fn all() -> CandidateFilters {
    CandidateFilters::default()
}

#[test]
fn terms_are_prefixes_ranked_by_bm25_with_the_name_weighted_highest() {
    let mut doc = node("d", "other", "c.rs");
    doc.docstring = Some("parse the user input".into());
    let nodes = [
        doc,
        node("n", "parser", "a.rs"),
        node("q", "x", "parse/b.rs"),
    ];
    let mut index = RankIndex::new(&nodes, true);
    let got = fts(&mut index, "pars", &all(), 10, 0);
    // A name hit weighs 20, a qualified-name hit (`parse/b.rs::x`) 5, a docstring hit 1.
    assert_eq!(ids(&got, |c| &c.id), ["n", "q", "d"]);
    assert!(got
        .windows(2)
        .all(|w| w[0].score > w[1].score && w[1].score > 0.0));
    assert!(fts(&mut index, "", &all(), 10, 0).is_empty());
}

#[test]
fn a_multi_token_phrase_needs_its_tokens_adjacent_in_one_column() {
    let mut apart = node("apart", "foo", "a.rs");
    apart.signature = Some("foo x bar".into());
    let nodes = [
        node("dotted", "foo.barrel", "a.rs"),
        apart,
        node("split", "foo", "bar.rs"),
    ];
    let mut index = RankIndex::new(&nodes, true);
    assert_eq!(
        ids(&fts(&mut index, "foo.bar", &all(), 10, 0), |c| &c.id),
        ["dotted"]
    );
    assert_eq!(
        ids(&fts(&mut index, "x-bar", &all(), 10, 0), |c| &c.id),
        ["apart"]
    );
}

#[test]
fn equal_scores_keep_row_order_and_filters_come_before_offset_and_limit() {
    // Same name, same token counts: equal bm25. Ids sort against row order on purpose.
    let nodes: Vec<Node> = ["z", "y", "x", "w"]
        .iter()
        .map(|id| node(id, "handler", "same.rs"))
        .chain([of_kind(NodeKind::Class, node("c", "handler", "same.rs"))])
        .collect();
    let mut index = RankIndex::new(&nodes, true);
    assert_eq!(
        ids(&fts(&mut index, "handler", &all(), 10, 0), |c| &c.id),
        ["z", "y", "x", "w", "c"]
    );
    let functions = CandidateFilters {
        kinds: vec![NodeKind::Function],
        fields: Some(FieldFilters {
            paths: vec!["same".into()],
            names: vec![],
        }),
        ..all()
    };
    assert_eq!(
        ids(&fts(&mut index, "handler", &functions, 1, 1), |c| &c.id),
        ["y", "x", "w"]
    );
}

#[test]
fn a_term_without_tokens_adds_nothing_and_alone_matches_nothing() {
    let nodes = [node("a", "alpha", "a.rs"), node("b", "beta", "b.rs")];
    let mut index = RankIndex::new(&nodes, true);
    assert!(fts(&mut index, "->", &all(), 10, 0).is_empty());
    assert_eq!(
        fts(&mut index, "alpha -> beta", &all(), 10, 0),
        fts(&mut index, "alpha beta", &all(), 10, 0)
    );
}

#[test]
fn ids_the_store_no_longer_holds_are_dropped() {
    let nodes = [node("kept", "widget", "a.rs")];
    let mut index = RankIndex::new(&nodes, true);
    let gone = node("gone", "widget", "b.rs");
    index.reader = Some(search_fixture::Corpus::new(&[nodes[0].clone(), gone]));
    assert_eq!(
        ids(&fts(&mut index, "widget", &all(), 10, 0), |c| &c.id),
        ["kept"]
    );
}
