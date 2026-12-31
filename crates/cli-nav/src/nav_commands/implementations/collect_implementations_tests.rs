// codechi:test rit
//! Hierarchy collection and test tags (fork 4fdda779 src/bin/codegraph.ts:2940-2966).

use super::collect_implementations;
use ::graph::graph::type_hierarchy::{HierarchyEntry, HierarchyRelation, TypeHierarchy};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

pub(super) fn node(id: &str, file: &str, language: Language, line: u32) -> Node {
    Node {
        id: id.into(), kind: NodeKind::Class, name: id.into(), qualified_name: id.into(),
        file_path: file.into(), language, start_line: line, end_line: line + 1,
        start_column: 0, end_column: 0, docstring: None, signature: None, visibility: None,
        is_exported: None, is_async: None, is_static: None, is_abstract: None,
        decorators: None, type_parameters: None, return_type: None, updated_at: 0,
    }
}

fn entry(node: Node, depth: u32, parent: &str, synthesized: bool) -> HierarchyEntry {
    HierarchyEntry {
        edge: Edge { source: node.id.clone(), target: parent.into(), kind: EdgeKind::Implements,
            metadata: None, line: None, column: None, provenance: None },
        node, depth, parent_id: parent.into(), relation: HierarchyRelation::Implements,
        synthesized, hidden_subtypes: 0,
    }
}

fn hierarchy(focus: &Node, descendants: Vec<HierarchyEntry>) -> TypeHierarchy {
    TypeHierarchy { focus: focus.clone(), ancestors: vec![], descendants, direct_subtypes: 7,
        direct_implementers: 3, bounded: true, polymorphic: false, overrides: vec![] }
}

#[test]
fn zut_depth_filter_preserves_order_and_hierarchy_counts() {
    let root = node("Root", "root.ts", Language::Typescript, 1);
    let result = collect_implementations(vec![vec![root]], 1, &mut |focus| Some(hierarchy(focus, vec![
        entry(node("First", "a.ts", Language::Typescript, 1), 1, "Root", false),
        entry(node("Deep", "b.ts", Language::Typescript, 1), 2, "First", false),
        entry(node("Second", "c.ts", Language::Typescript, 1), 1, "Root", false),
    ])), &mut |_| None);
    assert_eq!(result[0].rows.iter().map(|r| r.node.name.as_str()).collect::<Vec<_>>(), ["First", "Second"]);
    assert_eq!(result[0].direct_subtypes, 7);
    assert!(result[0].bounded);
}

#[test]
fn zut_via_names_only_deeper_parents() {
    let root = node("Root", "root.ts", Language::Typescript, 1);
    let result = collect_implementations(vec![vec![root]], 2, &mut |focus| Some(hierarchy(focus, vec![
        entry(node("Parent", "a.ts", Language::Typescript, 1), 1, "Root", false),
        entry(node("Child", "b.ts", Language::Typescript, 1), 2, "Parent", false),
    ])), &mut |_| None);
    assert_eq!(result[0].rows[0].via, None);
    assert_eq!(result[0].rows[1].via.as_deref(), Some("Parent"));
}

#[test]
fn zut_rust_sources_are_cached_across_groups_including_failed_reads() {
    let groups = vec![vec![node("A", "a.ts", Language::Typescript, 1)], vec![node("B", "b.ts", Language::Typescript, 1)]];
    let mut calls = Vec::new();
    let mut hierarchies = Vec::new();
    let result = collect_implementations(groups, 1, &mut |focus| {
        hierarchies.push(focus.id.clone());
        Some(hierarchy(focus, vec![
            entry(node("Rust", "src/lib.rs", Language::Rust, 1), 1, &focus.id, false),
            entry(node("Missing", "src/missing.rs", Language::Rust, 1), 1, &focus.id, false),
            entry(node("Ts", "src/client.ts", Language::Typescript, 1), 1, &focus.id, false),
        ]))
    }, &mut |path| { calls.push(path.to_string()); if path == "src/lib.rs" { Some("struct Rust;".into()) } else { None } });
    assert_eq!(hierarchies, ["A", "B"]);
    assert_eq!(calls, ["src/lib.rs", "src/missing.rs"]);
    assert_eq!(result.len(), 2);
    assert_eq!(result[1].rows.len(), 3);
}

#[test]
fn zut_cfg_test_module_marks_rust_node_as_test() {
    let root = node("Root", "root.rs", Language::Rust, 1);
    let result = collect_implementations(vec![vec![root]], 1, &mut |focus| Some(hierarchy(focus, vec![
        entry(node("Mock", "src/lib.rs", Language::Rust, 3), 1, "Root", false),
    ])), &mut |_| Some("#[cfg(test)]\nmod tests {\nstruct Mock;\n}\n".into()));
    assert!(result[0].rows[0].test);
}

#[test]
fn zut_tests_directory_marks_node_as_test() {
    let root = node("Root", "root.ts", Language::Typescript, 1);
    let result = collect_implementations(vec![vec![root]], 1, &mut |focus| Some(hierarchy(focus, vec![
        entry(node("Mock", "src/__tests__/mock.ts", Language::Typescript, 1), 1, "Root", false),
    ])), &mut |_| None);
    assert!(result[0].rows[0].test);
}

#[test]
fn zut_synthesized_flag_is_carried() {
    let root = node("Root", "root.ts", Language::Typescript, 1);
    let result = collect_implementations(vec![vec![root]], 1, &mut |focus| Some(hierarchy(focus, vec![
        entry(node("Made", "made.ts", Language::Typescript, 1), 1, "Root", true),
        entry(node("Parsed", "parsed.ts", Language::Typescript, 1), 1, "Root", false),
    ])), &mut |_| None);
    assert!(result[0].rows[0].synthesized);
    assert!(!result[0].rows[1].synthesized);
}

#[test]
fn zut_missing_hierarchy_has_no_rows_or_bounds() {
    let root = node("Root", "root.ts", Language::Typescript, 1);
    let mut calls = 0;
    let result = collect_implementations(vec![vec![root]], 2, &mut |_| { calls += 1; None }, &mut |_| panic!("no source should be read"));
    assert_eq!(calls, 1);
    assert!(result[0].rows.is_empty());
    assert_eq!(result[0].direct_subtypes, 0);
    assert!(!result[0].bounded);
}
