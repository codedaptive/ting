// codechi:test rit
//! Tests for file_lines.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::FakeStore;
use super::file_lines::file_lines;
use super::run_state::RunState;

#[test]
fn splits_lf_and_crlf_and_keeps_final_empty_line() {
    let store = FakeStore::default();
    let mut io = FakeIo::default();
    io.sources.insert("a".into(), "one\r\ntwo\nthree\rsolo\n".into());
    let mut st = RunState::new(&store, &io);
    assert_eq!(&*file_lines(&mut st, "a").unwrap(), ["one", "two", "three\rsolo", ""]);
    assert!(file_lines(&mut st, "missing").is_none());
}
