// codechi:test rit
//! `pick`: own file, then the same-stem header, then the most shared leading directories, the first on a tie (fork
//! `pick`, cpp-supertypes.ts:422-437).

use super::pick::pick;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn at(id: &str, file: &str) -> Node {
    node(id, NodeKind::Struct, "T", "T", file, Language::C, 1)
}

fn picked(nodes: &[Node], file: &str) -> Option<String> {
    let refs: Vec<&Node> = nodes.iter().collect();
    pick(&refs, file).map(|n| n.id.clone())
}

#[test]
fn zut_own_file_first() {
    let nodes = [at("far", "x/y.h"), at("own", "src/a.c")];
    assert_eq!(picked(&nodes, "src/a.c").as_deref(), Some("own"));
}

#[test]
fn zut_same_stem_header_next() {
    let nodes = [at("near", "src/b.h"), at("header", "src/a.h")];
    assert_eq!(picked(&nodes, "src/a.c").as_deref(), Some("header"));
}

#[test]
fn zut_most_shared_directories_then_first_on_tie() {
    let nodes = [at("other", "lib/b.h"), at("deep", "src/net/b.h"), at("deep2", "src/net/c.h")];
    assert_eq!(picked(&nodes, "src/net/a.c").as_deref(), Some("deep"));
    let tie = [at("first", "x/b.h"), at("second", "y/b.h")];
    assert_eq!(picked(&tie, "z/a.c").as_deref(), Some("first"));
}

#[test]
fn zut_none_for_no_nodes() {
    assert_eq!(picked(&[], "a.c"), None);
}
