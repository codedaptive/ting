// codechi:test rit
use super::{fake_reads_tests::{edge, ids, node, reference, Reads}, orphans_store_over};
use crate::orphans::{FailedRef, IncomingUse, NodeDetail, OrphanNode, OrphansStore};
use shared::{EdgeKind, Visibility};
use serde_json::json;
use std::collections::{BTreeSet, HashMap};

#[test]
fn symbols_overlapping_selects_path_and_inclusive_span() {
    let mut a = node("a", "Alpha", "function", "a.rs");
    a.start_line = 3; a.end_line = 7;
    let reads = Reads { nodes: vec![a, node("b", "Beta", "function", "b.rs"), node("c", "Later", "function", "a.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).symbols_overlapping("a.rs", 7, 8).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!((&*got[0].id, &*got[0].name, &*got[0].kind, &*got[0].path, &*got[0].span), ("a", "Alpha", "function", "a.rs", "L3-L7"));
}

#[test]
fn nodes_by_ids_maps_selected_nodes_to_blast_nodes() {
    let reads = Reads { nodes: vec![node("a", "Alpha", "class", "a.rs"), node("b", "Beta", "function", "b.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).nodes_by_ids(&ids(&["b", "missing"])).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!((&*got[0].id, &*got[0].name, &*got[0].kind, &*got[0].path, &*got[0].span), ("b", "Beta", "function", "b.rs", "L10-L20"));
}

#[test]
fn details_map_selected_nodes_columns_language_and_modifiers() {
    let mut a = node("a", "Alpha", "method", "a.rs");
    a.visibility = Some(Visibility::Protected); a.is_static = Some(true);
    let reads = Reads { nodes: vec![a, node("b", "Beta", "function", "b.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).details(&ids(&["a", "b", "missing"])).unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got.get("a"), Some(&NodeDetail { language: "rust".into(), start_column: 2, end_column: 9, visibility: Some(Visibility::Protected), is_static: Some(true) }));
    assert_eq!(got.get("b").map(|d| (d.visibility, d.is_static)), Some((None, None)));
}

#[test]
fn types_named_intersects_names_and_kinds_listing_each_node_once() {
    let reads = Reads { nodes: vec![node("a", "Widget", "class", "a.rs"), node("b", "Widget", "function", "b.rs"), node("c", "Other", "class", "c.rs")], ..Default::default() };
    let got = orphans_store_over(&reads).types_named(&ids(&["Widget", "Widget"]), &["class"]).unwrap();
    assert_eq!(got, vec![OrphanNode { id: "a".into(), name: "Widget".into(), kind: "class".into(), path: "a.rs".into(), start_line: 10, end_line: 20, start_column: 2, end_column: 9, language: "rust".into() }]);
}

#[test]
fn types_named_with_no_kinds_is_empty() {
    let reads = Reads { nodes: vec![node("a", "Widget", "class", "a.rs")], ..Default::default() };
    assert!(orphans_store_over(&reads).types_named(&ids(&["Widget"]), &[]).unwrap().is_empty());
}

#[test]
fn incoming_uses_joins_nodes_filters_non_uses_and_preserves_fields() {
    let mut explicit = edge("src", "dst", EdgeKind::References);
    explicit.line = Some(16);
    explicit.metadata = Some(json!({"resolvedBy":"scope"}).as_object().unwrap().clone());
    // The source's span and columns differ from the target's (10-20, 2/9), so each field shows which end it came from.
    let mut src = node("src", "Caller", "function", "caller.rs");
    src.start_line = 30; src.end_line = 44; src.start_column = 4; src.end_column = 17;
    let reads = Reads { nodes: vec![src, node("dst", "Target", "class", "target.rs")], edges: vec![edge("src", "dst", EdgeKind::Calls), explicit, edge("src", "dst", EdgeKind::Contains), edge("src", "dst", EdgeKind::Exports), edge("missing", "dst", EdgeKind::Calls), edge("src", "missing", EdgeKind::Calls)], ..Default::default() };
    let mut got = orphans_store_over(&reads).incoming_uses(&ids(&["dst", "missing"])).unwrap();
    got.sort_by(|a, b| a.kind.cmp(&b.kind));
    assert_eq!(got, vec![
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"calls".into(), line:30, recorded_line:None, column:None, metadata:None, source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
        IncomingUse { source:"src".into(), target:"dst".into(), target_path:"target.rs".into(), kind:"references".into(), line:16, recorded_line:Some(16), column:None, metadata:Some(json!({"resolvedBy":"scope"}).as_object().unwrap().clone()), source_name:"Caller".into(), source_path:"caller.rs".into(), source_start:30, source_end:44, source_start_column:4, source_end_column:17 },
    ]);
}

#[test]
fn parents_only_containment_edges_grouped_by_child() {
    let reads = Reads { edges: vec![edge("p", "c", EdgeKind::Contains), edge("q", "c", EdgeKind::Contains), edge("x", "c", EdgeKind::Calls), edge("p", "other", EdgeKind::Contains)], ..Default::default() };
    let mut got = orphans_store_over(&reads).parents(&ids(&["c", "absent"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("c".into(), ids(&["p", "q"]))]));
}

#[test]
fn conformances_only_implements_and_extends_grouped_by_source() {
    let reads = Reads { edges: vec![edge("s", "i", EdgeKind::Implements), edge("s", "e", EdgeKind::Extends), edge("s", "c", EdgeKind::Calls), edge("other", "i", EdgeKind::Implements)], ..Default::default() };
    let mut got = orphans_store_over(&reads).conformances(&ids(&["s", "absent"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("s".into(), ids(&["e", "i"]))]));
}

#[test]
fn member_names_join_targets_deduplicate_and_filter_edges() {
    let reads = Reads { nodes: vec![node("a", "run", "method", "a.rs"), node("b", "run", "method", "b.rs"), node("c", "skip", "method", "c.rs")], edges: vec![edge("s", "a", EdgeKind::Contains), edge("s", "b", EdgeKind::Contains), edge("s", "missing", EdgeKind::Contains), edge("s", "c", EdgeKind::Calls), edge("other", "c", EdgeKind::Contains)], ..Default::default() };
    assert_eq!(orphans_store_over(&reads).member_names(&ids(&["s", "absent"])).unwrap(), HashMap::from([("s".into(), BTreeSet::from(["run".into()]))]));
}

#[test]
fn external_conformances_only_include_failed_implements_and_extends() {
    let reads = Reads { failed: vec![reference("s", "pkg::Trait", EdgeKind::Implements, None), reference("s", "Base", EdgeKind::Extends, None), reference("s", "Noise", EdgeKind::Calls, None), reference("other", "Else", EdgeKind::Extends, None)], ..Default::default() };
    let mut got = orphans_store_over(&reads).external_conformances(&ids(&["s"])).unwrap();
    for values in got.values_mut() { values.sort(); }
    assert_eq!(got, HashMap::from([("s".into(), ids(&["Base", "pkg::Trait"]))]));
}

#[test]
fn failed_refs_named_maps_tail_paths_language_and_from_span() {
    let mut no_language = reference("src", "pkg::run/2", EdgeKind::Calls, None);
    no_language.language = None;
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![no_language, reference("src", "pkg::run/2", EdgeKind::Calls, Some("")), reference("src", "pkg::run/2", EdgeKind::Calls, Some("use.rs")), reference("src", "other", EdgeKind::Calls, None), reference("missing", "pkg::run/2", EdgeKind::Calls, None)], ..Default::default() };
    let mut got = orphans_store_over(&reads).failed_refs_named(&ids(&["run"])).unwrap();
    got.sort_by(|a, b| (&a.path, &a.language).cmp(&(&b.path, &b.language)));
    assert_eq!(got, vec![
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"".into(), path:"caller.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"rust".into(), path:"caller.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
        FailedRef { name_tail:"run".into(), reference_name:"pkg::run/2".into(), reference_kind:"calls".into(), language:"rust".into(), path:"use.rs".into(), line:14, from_node:"src".into(), from_path:"caller.rs".into(), from_start:10, from_end:20, from_start_column:2, from_end_column:9 },
    ]);
}

#[test]
fn failed_refs_named_uses_kind_specific_import_tail() {
    let reads = Reads { nodes: vec![node("src", "Caller", "function", "caller.rs")], failed: vec![reference("src", "package:app/widget.dart", EdgeKind::Imports, None)], ..Default::default() };
    let got = orphans_store_over(&reads).failed_refs_named(&ids(&["widget"])).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].name_tail, "widget");
    assert_eq!(got[0].reference_kind, "imports");
}

#[test]
fn empty_id_and_name_lists_do_not_read() {
    let reads = Reads::default();
    let store = orphans_store_over(&reads);
    assert!(store.nodes_by_ids(&[]).unwrap().is_empty());
    assert!(store.details(&[]).unwrap().is_empty());
    assert!(store.incoming_uses(&[]).unwrap().is_empty());
    assert!(store.parents(&[]).unwrap().is_empty());
    assert!(store.types_named(&[], &["class"]).unwrap().is_empty());
    assert!(store.conformances(&[]).unwrap().is_empty());
    assert!(store.member_names(&[]).unwrap().is_empty());
    assert!(store.external_conformances(&[]).unwrap().is_empty());
    assert!(store.failed_refs_named(&[]).unwrap().is_empty());
    assert_eq!(reads.calls.get(), 0);
}
