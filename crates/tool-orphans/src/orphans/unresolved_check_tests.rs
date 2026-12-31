// codechi:test rit
//! Tests for unresolved_check.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::run_state::RunState;
use super::suspect::Suspect;
use super::unresolved_check::unresolved_check;
use super::FailedRef;
use crate::report::{OrphanEntry, OrphansReport};

#[test]
fn only_outside_references_in_the_same_language_family_are_evidence() {
    let reference = |language: &str, path: &str, from: &str, line: u32| FailedRef {
        name_tail: "run".into(), reference_name: "pkg.run".into(), reference_kind: "calls".into(),
        language: language.into(), path: path.into(), line, from_node: from.into(), from_path: path.into(),
        from_start: line, from_end: line, from_start_column: 0, from_end_column: 40,
    };
    let store = FakeStore { failed: vec![reference("typescript", "a.ts", "target", 2), reference("rust", "r.rs", "r", 1), reference("tsx", "b.tsx", "caller", 8)], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let suspect = Suspect { s: node("target", "run", "function", "a.ts", 1, 3, "typescript"), entry: OrphanEntry { name: "run".into(), ..Default::default() } };
    let mut report = OrphansReport::default();
    let left = unresolved_check(&mut st, vec![suspect], &mut report).unwrap();
    assert!(left.is_empty());
    assert_eq!(report.guessed.len(), 1);
    assert_eq!(report.guessed[0].unresolved_count, 1);
    assert_eq!(report.guessed[0].unresolved[0].path, "b.tsx");
    assert_eq!(report.guessed[0].unresolved[0].line, 8);
}
