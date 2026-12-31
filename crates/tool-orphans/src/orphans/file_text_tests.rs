// codechi:test rit
//! Tests for file_text.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::FakeStore;
use super::file_text::file_text;
use super::run_state::RunState;
use std::rc::Rc;

#[test]
fn cached_text_and_missing_result_take_precedence_over_io() {
    let store = FakeStore::default();
    let mut io = FakeIo::default();
    io.sources.insert("a".into(), "new text".into());
    io.sources.insert("missing".into(), "now present".into());
    let mut st = RunState::new(&store, &io);
    st.texts.insert("a".into(), Some(Rc::from("original text")));
    st.texts.insert("missing".into(), None);
    assert_eq!(file_text(&mut st, "a").as_deref(), Some("original text"));
    assert!(file_text(&mut st, "missing").is_none());
}
