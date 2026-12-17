// codechi:test rit
//! Tests for search_once.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::FakeStore;
use super::hit_lines::HitLines;
use super::run_state::RunState;
use super::search_once::search_once;
use super::{SearchHits, TextHit};
use crate::report::OrphansReport;

#[test]
fn attributes_batch_hits_using_full_source_and_preserves_max_unread() {
    let store = FakeStore::default();
    let mut io = FakeIo::default();
    io.sources.insert("a.ts".into(), "alpha beta\n".into());
    io.answers.borrow_mut().push_back(Ok(SearchHits { hits: vec![TextHit { path: "a.ts".into(), line: 1, text: "alpha".into() }], truncated: true, unread: 2 }));
    let mut st = RunState::new(&store, &io);
    let mut hits = HitLines::new();
    let mut report = OrphansReport { search_unread: 5, ..Default::default() };
    assert!(search_once(&mut st, &mut hits, &mut report, &["alpha".into(), "beta".into()], 10).unwrap());
    assert_eq!(hits["alpha"]["a.ts"].iter().copied().collect::<Vec<_>>(), [1]);
    assert_eq!(hits["beta"]["a.ts"].iter().copied().collect::<Vec<_>>(), [1]);
    assert_eq!(report.search_unread, 5);
}
