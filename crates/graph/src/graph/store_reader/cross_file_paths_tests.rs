// codechi:test zit
//! `cross_file_paths`: the files at the far end of a file's edges, from batched store reads, as the in-memory
//! reader lists them.

use ::shared::EdgeKind as E;
use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::test_support::edge;
use crate::graph::test_support::file;
use crate::graph::test_support::node;

use super::cross_file_paths::cross_file_paths;
use super::test_index::TestIndex;

#[test]
fn rit_far_files_first_seen_without_contains_or_the_file_itself() {
    let rs = Language::Rust;
    let nodes = [
        node("a1", K::Function, "a1", "a1", "a.rs", rs, 1),
        node("a2", K::Function, "a2", "a2", "a.rs", rs, 5),
        node("b1", K::Function, "b1", "b1", "b.rs", rs, 1),
        node("c1", K::Function, "c1", "c1", "c.rs", rs, 1),
        node("d1", K::Module, "d1", "d1", "d.rs", rs, 1),
    ];
    let edges = [
        edge("a2", "b1", E::Calls, Some(6)),
        edge("a1", "c1", E::References, Some(2)),
        edge("a1", "b1", E::Calls, Some(3)),
        edge("a1", "a2", E::Calls, Some(4)),
        edge("a1", "d1", E::Contains, None),
        edge("a1", "gone", E::Calls, Some(9)),
        edge("c1", "a2", E::Calls, Some(2)),
        edge("d1", "a1", E::Contains, None),
    ];
    let files = [file("a.rs", rs), file("b.rs", rs)];
    let index = TestIndex::new("cross-file", &nodes, &edges, &files);
    let store = &index.graph;
    assert_eq!(cross_file_paths(store, "a.rs", true), ["b.rs", "c.rs"]);
    assert_eq!(cross_file_paths(store, "a.rs", false), ["c.rs"]);
    assert_eq!(cross_file_paths(store, "b.rs", false), ["a.rs"]);
    assert!(cross_file_paths(store, "none.rs", true).is_empty());
}
