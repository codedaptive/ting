// codechi:test zit
use super::*;
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
struct Facts {
    std_method: bool,
    definitions: usize,
    imports: Vec<String>,
    members: Vec<(String, String)>,
    calls: RefCell<BTreeMap<String, usize>>,
}

impl Facts {
    fn count(&self, key: String) {
        *self.calls.borrow_mut().entry(key).or_default() += 1;
    }
}

impl SuspectFacts for Facts {
    fn is_std_method(&self, _: &str, _: &str) -> bool { self.std_method }
    fn cargo_crate_map(&self) -> Vec<(String, String)> {
        self.count("cargo".into());
        self.members.clone()
    }
    fn definitions(&self, name: &str, language: &str) -> usize {
        self.count(format!("defs:{language}:{name}"));
        self.definitions
    }
    fn imports(&self, file: &str) -> Vec<String> {
        self.count(format!("imports:{file}"));
        self.imports.clone()
    }
}

fn row() -> CandidateRow {
    CandidateRow {
        caller_id: "caller".into(), caller_name: "call".into(),
        caller_file: "Sources/A/main.swift".into(), caller_language: "swift".into(),
        line: Some(10), ref_name: Some("f".into()), resolved_by: "exact-match".into(), confidence: 1.0,
        target_id: "target".into(), target_name: "f".into(), target_qualified_name: "T::f".into(),
        target_kind: "method".into(), target_file: "Sources/B/file.swift".into(), target_line: 4,
        target_language: "swift".into(),
    }
}

fn missing(row: CandidateRow, facts: &Facts) -> bool {
    rank_suspects([row], facts, &SuspectOptions::default())[0].flags.contains(&SuspectFlag::MissingImport)
}

#[test]
fn swift_missing_import_requires_known_distinct_modules_in_same_language() {
    let facts = Facts::default();
    assert!(missing(row(), &facts));
    let mut r = row();
    r.caller_language = "rust".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.caller_file = "App/main.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.target_file = "App/target.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.target_file = "Sources/A/other.swift".into();
    assert!(!missing(r, &facts));
    let mut r = row();
    r.caller_language = "python".into();
    r.target_language = "python".into();
    assert!(!missing(r, &facts));
}

#[test]
fn swift_import_prefix_and_c99_module_name_count() {
    let mut r = row();
    r.target_file = "Sources/mcp-benchmarker/file.swift".into();
    let facts = Facts { imports: vec!["mcp_benchmarker.Type".into()], ..Facts::default() };
    assert!(!missing(r, &facts));
    let facts = Facts { imports: vec!["mcp-benchmarker.Type".into()], ..Facts::default() };
    let mut r = row();
    r.target_file = "Sources/mcp-benchmarker/file.swift".into();
    assert!(missing(r, &facts));
}

fn rust_row(reference: &str) -> CandidateRow {
    let mut r = row();
    r.caller_language = "rust".into(); r.target_language = "rust".into();
    r.caller_file = "a/src/lib.rs".into(); r.target_file = "b/src/lib.rs".into();
    r.ref_name = Some(reference.into());
    r
}

#[test]
fn rust_import_and_qualified_reference_must_name_target_crate_exactly() {
    let mut facts = Facts { members: vec![("a".into(), "a".into()), ("b-pkg".into(), "b".into())], ..Facts::default() };
    assert!(missing(rust_row("f"), &facts));
    assert!(!missing(rust_row("b_pkg::f"), &facts));
    assert!(missing(rust_row("b_pkg_extra::f"), &facts));
    facts.imports = vec!["b_pkg".into()];
    assert!(!missing(rust_row("f"), &facts));
    facts.imports = vec!["b_pkg::f".into()];
    assert!(missing(rust_row("f"), &facts));
}

#[test]
fn flags_union_score_max_and_edge_count_include_omitted_edges() {
    use SuspectFlag::*;
    let facts = Facts { std_method: true, definitions: 2, imports: vec!["B".into()], ..Facts::default() };
    let mut a = row(); a.confidence = 0.7;
    let mut b = row(); b.caller_file = "Sources/C/main.swift".into(); b.confidence = 1.0;
    // Imports apply to both files, so make the target different on the second row instead.
    b.target_file = "Sources/D/file.swift".into();
    let result = rank_suspects([a, b], &facts, &SuspectOptions { limit: None, max_edges_per_target: 1 });
    let s = &result[0];
    assert_eq!(s.flags, vec![StdCollision, MissingImport, SeveralDefinitions, LowConfidence]);
    assert_eq!((s.score, s.edge_count, s.definitions), (9, 2, 2));
    assert_eq!(s.edges.len(), 1);
    assert_eq!(s.edges[0].flags, vec![StdCollision, MissingImport, SeveralDefinitions]);
}

#[test]
fn zero_edge_cap_still_counts_and_scores_every_row() {
    let mut a = row(); a.confidence = 0.7;
    let mut b = row(); b.confidence = 0.7;
    let s = rank_suspects([a, b], &Facts::default(), &SuspectOptions { limit: None, max_edges_per_target: 0 });
    assert_eq!((s[0].edge_count, s[0].score), (2, 4));
    assert!(s[0].edges.is_empty());
    assert_eq!(s[0].flags, vec![SuspectFlag::MissingImport, SuspectFlag::LowConfidence]);
}

#[test]
fn edge_cap_keeps_best_after_multiple_trims() {
    let mut rows = Vec::new();
    for line in [8, 7, 6, 5, 4, 3, 2, 1] {
        let mut r = row(); r.line = Some(line); rows.push(r);
    }
    let s = rank_suspects(rows, &Facts::default(), &SuspectOptions { limit: None, max_edges_per_target: 2 });
    assert_eq!(s[0].edge_count, 8);
    assert_eq!(s[0].edges.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(1), Some(2)]);
}

#[test]
fn edge_order_is_score_file_line_then_id_with_missing_line_last() {
    let facts = Facts { imports: vec!["B".into()], ..Facts::default() };
    let mut rows = Vec::new();
    for (id, file, line, confidence) in [("z", "z.swift", Some(1), 0.7), ("n", "a.swift", None, 1.0), ("b", "a.swift", Some(2), 1.0), ("a", "a.swift", Some(2), 1.0), ("x", "b.swift", Some(1), 1.0)] {
        let mut r = row(); r.caller_id = id.into(); r.caller_file = file.into(); r.line = line; r.confidence = confidence; rows.push(r);
    }
    let s = rank_suspects(rows, &facts, &SuspectOptions::default());
    assert_eq!(s[0].edges.iter().map(|e| e.caller_id.as_str()).collect::<Vec<_>>(), ["z", "a", "b", "n", "x"]);
}

#[test]
fn target_order_uses_count_utf16_name_id_and_limit() {
    let mut rows = Vec::new();
    for (id, name) in [("z", "\u{FF61}"), ("b", "\u{1F600}"), ("a", "\u{1F600}"), ("count", "z")] {
        let mut r = row(); r.target_id = id.into(); r.target_qualified_name = name.into(); rows.push(r);
    }
    let mut extra = row(); extra.target_id = "count".into(); extra.target_qualified_name = "z".into(); rows.push(extra);
    let options = SuspectOptions { limit: Some(3), max_edges_per_target: 5 };
    let s = rank_suspects(rows, &Facts::default(), &options);
    assert_eq!(s.iter().map(|v| v.target_id.as_str()).collect::<Vec<_>>(), ["count", "a", "b"]);
}

#[test]
fn identical_edge_sort_keys_preserve_input_order() {
    let mut a = row(); a.caller_name = "first".into();
    let mut b = row(); b.caller_name = "second".into();
    let s = rank_suspects([a, b], &Facts::default(), &SuspectOptions::default());
    assert_eq!(s[0].edges.iter().map(|e| e.caller_name.as_str()).collect::<Vec<_>>(), ["first", "second"]);
}

#[test]
fn low_confidence_cutoff_is_strict() {
    let mut a = row(); a.confidence = 0.8;
    let mut b = row(); b.confidence = 0.79;
    let s = rank_suspects([a, b], &Facts::default(), &SuspectOptions::default());
    assert_eq!(s[0].edges[0].flags, vec![SuspectFlag::MissingImport, SuspectFlag::LowConfidence]);
    assert_eq!(s[0].edges[1].flags, vec![SuspectFlag::MissingImport]);
}

#[test]
fn facts_are_cached_once_per_key() {
    let facts = Facts::default();
    let mut a = row(); a.target_id = "a".into();
    let mut b = row(); b.target_id = "b".into();
    let mut c = row(); c.target_id = "c".into(); c.target_name = "g".into(); c.caller_file = "Sources/C/main.swift".into();
    let result = rank_suspects([a, b, c], &facts, &SuspectOptions::default());
    assert_eq!(result.len(), 3);
    let calls = facts.calls.borrow();
    assert_eq!(calls.get("cargo"), Some(&1));
    assert_eq!(calls.get("defs:swift:f"), Some(&1));
    assert_eq!(calls.get("defs:swift:g"), Some(&1));
    assert_eq!(calls.get("imports:Sources/A/main.swift"), Some(&1));
    assert_eq!(calls.get("imports:Sources/C/main.swift"), Some(&1));
}
