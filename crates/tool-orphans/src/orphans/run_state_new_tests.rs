// codechi:test rit
//! Tests for run_state_new.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::FakeStore;
use super::run_state::RunState;

#[test]
fn new_run_starts_with_empty_caches() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let st = RunState::new(&store, &io);
    assert!(st.parsed_languages.is_empty());
    assert!(st.nodes.is_empty());
    assert!(st.texts.is_empty());
    assert!(st.lines.is_empty());
    assert!(st.parses.is_empty());
    assert!(st.parents.is_empty());
    assert!(st.containing.is_empty());
    assert!(st.groups.is_empty());
    assert!(st.type_keys.is_empty());
    assert!(st.uses.is_empty());
    assert!(st.conformances.is_empty());
    assert!(st.members.is_empty());
    assert!(st.main_types.is_empty());
}
