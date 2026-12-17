// codechi:test zit
//! A run memo keeps its answers within a run and forgets them when the run changes.

use super::run_lru_memo::RunLruMemo;

#[test]
fn answers_are_kept_within_a_run_and_forgotten_on_a_change() {
    let mut memo: RunLruMemo<&str> = RunLruMemo::new(4);
    memo.insert(1, "k", "one");
    // (run asked, key, expected answer)
    for (row, (run, key, expected)) in [
        (1, "k", Some("one")),
        (1, "other", None),
        (2, "k", None),
        (1, "k", None),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(memo.get(run, key), expected, "row {row}");
    }
    memo.insert(3, "k", "three");
    memo.insert(4, "j", "four");
    assert_eq!(memo.get(4, "j"), Some("four"), "an insert under a new run keeps it");
    assert_eq!(memo.get(4, "k"), None, "an insert under a new run forgets the old run");
}
