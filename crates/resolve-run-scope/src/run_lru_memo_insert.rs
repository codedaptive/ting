//! `RunLruMemo::insert`.

use crate::run_lru_memo::RunLruMemo;

impl<V> RunLruMemo<V> {
    /// Remembers `value` for `key` in `run`, first forgetting another run's answers.
    pub fn insert(&mut self, run: u64, key: &str, value: V) {
        self.for_run(run).insert(key, value);
    }
}
