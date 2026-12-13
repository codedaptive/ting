//! `RunLruMemo::get`.

use crate::run_lru_memo::RunLruMemo;

impl<V: Clone> RunLruMemo<V> {
    /// A copy of the answer `run` remembered for `key`; `None` when it remembered none, and always
    /// when the memo held another run's answers, which it forgets.
    pub fn get(&mut self, run: u64, key: &str) -> Option<V> {
        self.for_run(run).get(key)
    }
}
