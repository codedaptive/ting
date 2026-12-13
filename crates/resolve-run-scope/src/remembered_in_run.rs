//! `remembered_in_run`: an answer remembered for the current resolver run.

use std::cell::RefCell;
use std::thread::LocalKey;

use crate::current_run::current_run;
use crate::run_lru_memo::RunLruMemo;

/// The answer for `key` that this thread's current run remembered in `memo`, else `compute`'s,
/// remembered for the run. Outside a run, `compute`'s answer, remembered nowhere. `compute` runs
/// with `memo` released, so it may ask this memo or any other.
pub fn remembered_in_run<V: Clone + 'static>(
    memo: &'static LocalKey<RefCell<RunLruMemo<V>>>,
    key: &str,
    compute: impl FnOnce() -> V,
) -> V {
    let Some(run) = current_run() else {
        return compute();
    };
    if let Some(hit) = memo.with_borrow_mut(|answers| answers.get(run, key)) {
        return hit;
    }
    let answer = compute();
    memo.with_borrow_mut(|answers| answers.insert(run, key, answer.clone()));
    answer
}
