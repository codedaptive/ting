// codechi:test zut
use std::collections::HashMap;

use super::pair_reindexed_nodes::pair_reindexed_nodes;
use super::{Language, Node, NodeKind};

fn node(id: &str, file: &str, name: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn pairs(prior: &[Node], next: &[Node]) -> Vec<(String, String)> {
    let found: HashMap<String, String> = pair_reindexed_nodes(prior, next);
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort();
    found
}

#[test]
fn a_name_defined_once_pairs_across_a_line_shift_and_a_vanished_one_does_not() {
    let prior = [node("old-a", "f.rs", "a", 1), node("old-gone", "f.rs", "gone", 5)];
    let next = [node("new-a", "f.rs", "a", 9)];
    assert_eq!(pairs(&prior, &next), [("old-a".to_string(), "new-a".to_string())]);
}

#[test]
fn a_repeated_name_is_split_by_qualified_name() {
    let mut a = node("old-x", "f.rs", "run", 1);
    a.qualified_name = "X::run".into();
    let mut b = node("old-y", "f.rs", "run", 5);
    b.qualified_name = "Y::run".into();
    let (mut a2, mut b2) = (a.clone(), b.clone());
    a2.id = "new-x".into();
    b2.id = "new-y".into();
    a2.start_line = 20;
    let found = pairs(&[a, b], &[b2, a2]);
    assert_eq!(found, [("old-x".into(), "new-x".into()), ("old-y".into(), "new-y".into())]);
}

#[test]
fn twins_pair_by_position_only_when_both_sides_have_as_many() {
    let prior = [node("o1", "f.rs", "f", 1), node("o2", "f.rs", "f", 5)];
    let next = [node("n2", "f.rs", "f", 8), node("n1", "f.rs", "f", 2)];
    assert_eq!(pairs(&prior, &next), [("o1".into(), "n1".into()), ("o2".into(), "n2".into())]);
    assert!(pairs(&prior, &next[..1]).is_empty());
}
