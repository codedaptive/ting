// codechi:test zut
use std::collections::BTreeSet;

use super::definition_changes::definition_changes;
use crate::engine::engine_test_support::node;

#[test]
fn each_path_gets_its_before_and_after_nodes_and_no_old_text() {
    let paths: BTreeSet<String> = ["a.rs".to_string(), "b.rs".to_string()].into();
    let before = |path: &str| if path == "a.rs" { vec![node("a1", "a.rs", "old", 1)] } else { vec![] };
    let after = |path: &str| if path == "b.rs" { vec![node("b1", "b.rs", "new", 2)] } else { vec![] };
    let changes = definition_changes(&paths, &before, &after);
    let rows: Vec<_> = changes
        .iter()
        .map(|change| (change.path.as_str(), change.before.len(), change.after.len(), change.before_text.is_none()))
        .collect();
    assert_eq!(rows, [("a.rs", 1, 0, true), ("b.rs", 0, 1, true)]);
}
