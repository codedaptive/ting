//! `LruMemo::new`.

use super::lru_memo::LruMemo;

impl<V> LruMemo<V> {
    /// An empty memo holding at most `capacity` entries.
    pub fn new(capacity: usize) -> Self {
        LruMemo {
            capacity,
            clock: 0,
            entries: Default::default(),
            log: Default::default(),
        }
    }
}
