//! `RunLruMemo::for_run`.

use crate::run_lru_memo::RunLruMemo;
use resolve_base_cache::lru_memo::LruMemo;

impl<V> RunLruMemo<V> {
    /// The answers of `run`: when the memo holds another run's, it drops them for an empty memo of
    /// the same capacity and belongs to `run` from then on.
    pub fn for_run(&mut self, run: u64) -> &mut LruMemo<V> {
        if self.run != run {
            self.answers = LruMemo::new(self.capacity);
            self.run = run;
        }
        &mut self.answers
    }
}
