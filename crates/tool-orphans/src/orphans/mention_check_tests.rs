// codechi:test rit
//! Tests for mention_check.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::mention_check::mention_check;
use super::run_state::RunState;
use super::suspect::Suspect;
use super::{SearchHits, TextHit};
use crate::report::{OrphanEntry, OrphansReport};

#[test]
fn outside_mentions_make_a_guess_and_own_mentions_do_not() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    io.answers.borrow_mut().push_back(Ok(SearchHits { hits: vec![
        TextHit { path: "a.ts".into(), line: 2, text: "run".into() },
        TextHit { path: "z.ts".into(), line: 7, text: "run".into() },
    ], truncated: false, unread: 2 }));
    let mut st = RunState::new(&store, &io);
    let suspect = Suspect { s: node("a", "run", "function", "a.ts", 1, 3, "typescript"), entry: OrphanEntry { id: "a".into(), name: "run".into(), ..Default::default() } };
    let mut report = OrphansReport::default();
    mention_check(&mut st, vec![suspect], &mut report).unwrap();
    assert!(report.orphans.is_empty());
    assert_eq!(report.guessed.len(), 1);
    assert_eq!(report.guessed[0].mention_count, 1);
    assert_eq!(report.guessed[0].mentions[0].path, "z.ts");
    assert_eq!(report.guessed[0].mentions[0].line, 7);
    assert_eq!(report.search_unread, 2);
}

#[test]
fn operator_is_orphaned_without_a_search() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let suspect = Suspect { s: node("a", "==", "function", "a.swift", 1, 1, "swift"), entry: OrphanEntry { name: "==".into(), ..Default::default() } };
    let mut report = OrphansReport::default();
    mention_check(&mut st, vec![suspect], &mut report).unwrap();
    assert_eq!(report.orphans[0].name, "==");
    assert!(report.guessed.is_empty());
    assert!(io.calls.borrow().is_empty());
}
