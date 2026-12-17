// codechi:test zit
//! `group_definitions`: one group per (file, qualified name), and the file hint.

use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::symbol_lookup::group_definitions;
use crate::graph::test_support::node;

#[test]
fn same_file_overloads_group_together_and_a_file_hint_narrows() {
    let ts = Language::Typescript;
    let nodes = vec![
        node("a1", K::Method, "f", "C::f", "src/a.ts", ts, 1),
        node("b", K::Method, "f", "C::f", "src/b.ts", ts, 1),
        node("a2", K::Method, "f", "C::f", "src/a.ts", ts, 9),
    ];
    let all = group_definitions(&nodes, None);
    let ids: Vec<Vec<&str>> = all
        .groups
        .iter()
        .map(|g| g.iter().map(|n| n.id.as_str()).collect())
        .collect();
    assert_eq!(ids, [vec!["a1", "a2"], vec!["b"]]);
    assert!(!all.filtered_out);
    let pinned = group_definitions(&nodes, Some("./b.ts"));
    assert_eq!(pinned.groups.len(), 1);
    assert_eq!(pinned.groups[0][0].id, "b");
    let missed = group_definitions(&nodes, Some("zzz.ts"));
    assert_eq!(missed.groups.len(), 2);
    assert!(missed.filtered_out);
    assert!(!group_definitions(&nodes, Some("")).filtered_out);
}
