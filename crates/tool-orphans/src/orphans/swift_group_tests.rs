// codechi:test rit
//! Tests for swift_group.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::run_state::RunState;
use super::swift_group::swift_group;

// The crate's own real parser (swift_group -> file_parse -> crate::parse): integration.
mod integration {
    use super::super::fake_orphans_io_tests::FakeIo;
    use super::super::fake_orphans_store_tests::{node, FakeStore};
    use super::super::run_state::RunState;
    use super::super::swift_group::swift_group;

    #[test]
    fn rit_groups_only_proven_equal_swift_type_paths() {
        let a = node("a", "Widget", "struct", "a.swift", 1, 1, "swift");
        let b = node("b", "Widget", "class", "b.swift", 1, 1, "swift");
        let c = node("c", "Widget", "struct", "c.swift", 2, 2, "swift");
        let store = FakeStore::default();
        let mut io = FakeIo::default();
        io.sources.insert("a.swift".into(), "struct Widget {}".into());
        io.sources.insert("b.swift".into(), "extension Widget {}".into());
        io.sources.insert("c.swift".into(), "enum Other {\nstruct Widget {}\n}".into());
        let mut st = RunState::new(&store, &io);
        st.parsed_languages.push("swift".into());
        st.groups.insert(("swift".into(), "Widget".into()), vec![a.clone(), b, c]);
        assert_eq!(swift_group(&mut st, &a).iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }
}

#[test]
fn zut_unproven_swift_and_other_languages_remain_alone() {
    let a = node("a", "Widget", "struct", "missing.swift", 1, 1, "swift");
    let b = node("b", "Widget", "struct", "other.swift", 1, 1, "swift");
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.parsed_languages.push("swift".into());
    st.groups.insert(("swift".into(), "Widget".into()), vec![a.clone(), b]);
    assert_eq!(swift_group(&mut st, &a), [a]);
    let ts = node("t", "Widget", "class", "a.ts", 1, 1, "typescript");
    assert_eq!(swift_group(&mut st, &ts), [ts]);
}
