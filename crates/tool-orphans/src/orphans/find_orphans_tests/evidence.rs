// codechi:test rit
use crate::orphans::{find_orphans, FailedRef};
use super::super::fake_orphans_io_tests::FakeIo;
use super::super::fake_orphans_store_tests::{file, node, FakeStore};
use tool_support::queries_shared::ChangeStatus;

fn failed(name: &str, reference: &str, language: &str, path: &str, line: u32) -> FailedRef {
    FailedRef { name_tail: name.into(), reference_name: reference.into(), reference_kind: "calls".into(), language: language.into(), path: path.into(), line, from_node: format!("caller-{path}-{line}"), from_path: path.into(), from_start: line, from_end: line, from_start_column: 0, from_end_column: 40 }
}

#[test]
fn unresolved_refs_apply_language_family_and_own_span() {
    let mut inside = failed("run", "run", "typescript", "a.ts", 2);
    inside.from_node = "target".into(); inside.from_start = 1; inside.from_end = 3;
    let store = FakeStore { nodes: vec![node("target", "run", "function", "a.ts", 1, 3, "typescript")], failed: vec![inside, failed("run", "pkg.run", "rust", "r.rs", 1), failed("run", "pkg.run", "tsx", "b.tsx", 8)], ..Default::default() };
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    assert_eq!(report.guessed.len(), 1);
    assert_eq!(report.guessed[0].unresolved_count, 1);
    assert_eq!(report.guessed[0].unresolved[0].path, "b.tsx");
}

#[test]
fn unresolved_evidence_ranks_container_then_own_file_then_rest() {
    let mut store = FakeStore { nodes: vec![node("type", "Bx", "class", "a.ts", 1, 12, "typescript"), node("target", "run", "method", "a.ts", 2, 3, "typescript")], failed: vec![failed("run", "pkg.run", "typescript", "aa.ts", 1), failed("run", "pkg.run", "typescript", "a.ts", 9), failed("run", "pkg.Bx.run", "typescript", "zz.ts", 2)], ..Default::default() };
    store.parents.insert("target".into(), vec!["type".into()]);
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Modified, &[(2, 2)])], &FakeIo::default()).unwrap();
    let g = report.guessed.iter().find(|e| e.entry.name == "run").unwrap();
    assert_eq!(g.unresolved.iter().map(|e| e.path.as_str()).collect::<Vec<_>>(), ["zz.ts", "a.ts", "aa.ts"]);
}

#[test]
fn unresolved_keeps_first_twenty_but_counts_all() {
    let store = FakeStore { nodes: vec![node("t", "run", "function", "a.ts", 1, 2, "typescript")], failed: (1..=25).rev().map(|line| failed("run", "pkg.run", "typescript", "z.ts", line)).collect(), ..Default::default() };
    let report = find_orphans(&store, &[file("a.ts", ChangeStatus::Added, &[])], &FakeIo::default()).unwrap();
    let g = &report.guessed[0];
    assert_eq!(g.unresolved_count, 25); assert_eq!(g.unresolved.len(), 20);
    assert_eq!(g.unresolved[0].line, 1); assert_eq!(g.unresolved[19].line, 20);
}
