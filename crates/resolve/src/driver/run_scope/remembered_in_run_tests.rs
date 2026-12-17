// codechi:test zit
//! An answer is computed once per run and never remembered outside one.

use std::cell::{Cell, RefCell};

use super::remembered_in_run::remembered_in_run;
use super::run_lru_memo::RunLruMemo;
use super::run_scope::RunScope;

thread_local! {
    static ANSWERS: RefCell<RunLruMemo<u32>> = RefCell::new(RunLruMemo::new(8));
}

#[test]
fn an_answer_is_computed_once_per_run() {
    let computed = Cell::new(0);
    let ask = || {
        remembered_in_run(&ANSWERS, "k", || {
            computed.set(computed.get() + 1);
            42
        })
    };
    // (run entered, or none; total computes so far, after asking twice)
    for (row, (run, computes)) in [(None, 2), (Some(5), 3), (Some(5), 3), (Some(6), 4), (None, 6)]
        .into_iter()
        .enumerate()
    {
        let _run = run.map(RunScope::enter);
        assert_eq!((ask(), ask()), (42, 42), "row {row}");
        assert_eq!(computed.get(), computes, "row {row}");
    }
}
