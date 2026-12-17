// codechi:test rit
//! Tests for prepare_run.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{blast, edge, node, FakeStore};
use super::prepare_run::prepare_run;
use super::run_state::RunState;

#[test]
fn details_parsed_languages_containers_and_uses_are_loaded() {
    let ts = node("a", "run", "function", "a.ts", 2, 2, "typescript");
    let rs = node("r", "work", "function", "b.rs", 1, 1, "rust");
    let swift = node("s", "draw", "function", "c.swift", 1, 1, "swift");
    let class = node("c", "Widget", "class", "a.ts", 1, 5, "typescript");
    let rows = [
        ("typescript only", vec![ts.clone()], vec!["typescript"], vec![]),
        ("rust", vec![ts.clone(), rs.clone()], vec!["typescript", "rust"], vec!["rust"]),
        ("swift before rust", vec![swift.clone(), ts.clone(), rs.clone()], vec!["swift", "typescript", "rust"], vec!["rust", "swift"]),
    ];
    for (label, added, languages, parsed) in rows {
        let mut store = FakeStore {
            nodes: vec![ts.clone(), rs.clone(), swift.clone(), class.clone()],
            uses: vec![edge("caller", "a", "d.ts", "a.ts", "calls", 9, 9)],
            ..Default::default()
        };
        store.parents.insert("a".into(), vec!["c".into()]);
        let io = FakeIo::default();
        let mut st = RunState::new(&store, &io);
        let raw: Vec<_> = added.iter().map(blast).collect();
        let result = prepare_run(&mut st, &raw).unwrap();
        assert_eq!(result.iter().map(|n| n.language.as_str()).collect::<Vec<_>>(), languages, "{label}");
        assert_eq!(st.parsed_languages, parsed, "{label}");
        assert_eq!(st.containing["a"].iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["c"], "{label}");
        assert_eq!(st.uses["a"].iter().map(|u| u.source.as_str()).collect::<Vec<_>>(), ["caller"], "{label}");
    }
}
