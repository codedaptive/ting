//! `RunLruMemo::new`.

use crate::run_lru_memo::RunLruMemo;
use resolve_base_cache::lru_memo::LruMemo;

impl<V> RunLruMemo<V> {
    /// An empty memo of at most `capacity` answers, in no run yet.
    pub fn new(capacity: usize) -> Self {
        RunLruMemo {
            run: 0,
            capacity,
            answers: LruMemo::new(capacity),
        }
    }
}
