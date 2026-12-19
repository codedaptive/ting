// codechi:test rit
use crate::orphans::find_orphans;
use super::super::fake_orphans_io_tests::FakeIo;
use super::super::fake_orphans_store_tests::{edge, file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;
use serde_json::json;

#[test]
fn containment_and_export_are_not_uses_and_own_span_or_ancestry_are_ignored() {
    let mut store = FakeStore { nodes: vec![node("t", "target", "function", "a.ts", 2, 10, "typescript")], ..Default::default() };
    store.uses = vec![edge("x", "t", "b.ts", "a.ts", "contains", 1, 1), edge("y", "t", "b.ts", "a.ts", "exports", 1, 1), edge("t", "t", "a.ts", "a.ts", "calls", 2, 10), edge("inside", "t", "a.ts", "a.ts", "calls", 4, 5), edge("nested", "t", "a.ts", "a.ts", "calls", 9, 12)];
    store.parents.insert("nested".into(), vec!["middle".into()]);
    store.parents.insert("middle".into(), vec!["t".into()]);
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.orphans.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["target"]);
}

#[test]
fn same_line_sibling_is_a_real_use_not_recursion() {
    let mut target = node("t", "target", "function", "a.ts", 1, 1, "typescript");
    target.start_column = 40; target.end_column = 70;
    let mut use_edge = edge("caller", "t", "a.ts", "a.ts", "calls", 1, 1);
    use_edge.source_start_column = 0; use_edge.source_end_column = 30;
    let store = FakeStore { nodes: vec![target], uses: vec![use_edge], ..Default::default() };
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert!(report.orphans.is_empty()); assert!(report.guessed.is_empty());
}

#[test]
fn guessed_uses_report_sorted_full_evidence_and_certain_use_suppresses() {
    use crate::report::GuessEdge;
    let mut later = edge("z", "t", "z.ts", "a.ts", "calls", 2, 2);
    later.source_name = "late".into();
    later.metadata = json!({"resolvedBy":"exact-match", "confidence":0.9}).as_object().cloned();
    let mut later_line = edge("m", "t", "b.ts", "a.ts", "calls", 8, 8);
    later_line.source_name = "middle".into();
    later_line.metadata = json!({"resolvedBy":"fuzzy", "confidence":0.4}).as_object().cloned();
    let mut tie_z = edge("z", "t", "b.ts", "a.ts", "calls", 4, 4);
    tie_z.source_name = "zulu".into();
    tie_z.metadata = json!({"resolvedBy":"fuzzy", "confidence":0.7}).as_object().cloned();
    let mut tie_a = edge("a", "t", "b.ts", "a.ts", "calls", 4, 4);
    tie_a.source_name = "alpha".into();
    tie_a.metadata = json!({"resolvedBy":"fuzzy", "confidence":0.8}).as_object().cloned();
    let mut store = FakeStore { nodes: vec![node("t", "target", "function", "a.ts", 1, 2, "typescript")], uses: vec![later, later_line, tie_z, tie_a], ..Default::default() };
    let files = [file("a.ts", ChangeStatus::Added, &[])];
    let report = find_orphans(&store, &files, &FakeIo::default()).unwrap();
    assert_eq!(report.guessed.len(), 1);
    assert_eq!(report.guessed[0].edge_count, 4);
    assert_eq!(report.guessed[0].edges, vec![
        GuessEdge { source: "a".into(), source_name: "alpha".into(), source_path: "b.ts".into(), line: 4, kind: "calls".into(), type_qualified: false, resolved_by: Some("fuzzy".into()), confidence: Some(0.8) },
        GuessEdge { source: "z".into(), source_name: "zulu".into(), source_path: "b.ts".into(), line: 4, kind: "calls".into(), type_qualified: false, resolved_by: Some("fuzzy".into()), confidence: Some(0.7) },
        GuessEdge { source: "m".into(), source_name: "middle".into(), source_path: "b.ts".into(), line: 8, kind: "calls".into(), type_qualified: false, resolved_by: Some("fuzzy".into()), confidence: Some(0.4) },
        GuessEdge { source: "z".into(), source_name: "late".into(), source_path: "z.ts".into(), line: 2, kind: "calls".into(), type_qualified: false, resolved_by: Some("exact-match".into()), confidence: Some(0.9) },
    ]);
    store.uses.push(edge("certain", "t", "c.ts", "a.ts", "references", 3, 3));
    let report = find_orphans(&store, &files, &FakeIo::default()).unwrap();
    assert!(report.guessed.is_empty()); assert!(report.orphans.is_empty());
}

#[test]
fn rit_swift_different_proven_type_paths_do_not_join() {
    let mut io = FakeIo::default();
    io.sources.insert("a.swift".into(), "enum A {\n struct Widget {}\n}\n".into());
    io.sources.insert("b.swift".into(), "enum B {\n struct Widget {}\n}\n".into());
    let mut a = node("a", "Widget", "struct", "a.swift", 2, 2, "swift"); a.start_column = 1;
    let mut b = node("b", "Widget", "struct", "b.swift", 2, 2, "swift"); b.start_column = 1;
    let store = FakeStore { nodes: vec![a, b], uses: vec![edge("caller", "b", "c.swift", "b.swift", "references", 1, 1)], ..Default::default() };
    let report = find_orphans(&store, &[file("a.swift", ChangeStatus::Added, &[])], &io).unwrap();
    assert_eq!(report.orphans.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["a"]);
}

#[test]
fn rit_swift_same_proven_path_joins_uses_but_unproven_and_other_languages_do_not() {
    for (language, a_src, b_src, expected) in [
        ("swift", Some("struct Widget {}"), Some("extension Widget {}"), false),
        ("swift", None, None, true),
        ("typescript", None, None, true),
    ] {
        let mut io = FakeIo::default();
        if let Some(src) = a_src { io.sources.insert("a.swift".into(), src.into()); }
        if let Some(src) = b_src { io.sources.insert("b.swift".into(), src.into()); }
        let store = FakeStore { nodes: vec![node("a", "Widget", "struct", "a.swift", 1, 1, language), node("b", "Widget", "struct", "b.swift", 1, 1, language)], uses: vec![edge("caller", "b", "c.swift", "b.swift", "references", 1, 1)], ..Default::default() };
        let report = find_orphans(&store, &[file("a.swift", ChangeStatus::Added, &[])], &io).unwrap();
        assert_eq!(!report.orphans.is_empty(), expected, "{language} {a_src:?}");
    }
}
