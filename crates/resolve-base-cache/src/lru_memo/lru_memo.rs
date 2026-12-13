//! `LruMemo`: a bounded map from a text key to a remembered answer, the least recently used entry
//! evicted first.

use super::lru_memo_slot::Slot;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

/// At most `capacity` answers by key (the fork's `LRUCache`): a `get` makes its entry the most
/// recently used, and an `insert` into a full memo evicts the least recently used one. A capacity
/// of 0 remembers nothing.
///
/// Recency is a counter stamped on each use. Each use also appends `(stamp, key)` to `log`, so
/// `log` runs oldest use first; an entry's earlier log lines go stale when it is used again,
/// removed or replaced, and eviction pops from the front of `log`, skipping each line whose stamp
/// is no longer its entry's. A hit therefore costs one map lookup and one push, with no tree to
/// rebalance. When `log` grows past `2 * capacity + 16` lines it is rebuilt from the live entries
/// in stamp order, which bounds its memory and keeps the eviction order exact.
#[derive(Debug)]
pub struct LruMemo<V> {
    pub(crate) capacity: usize,
    pub(super) clock: u64,
    pub(super) entries: HashMap<Arc<str>, Slot<V>>,
    pub(super) log: VecDeque<(u64, Arc<str>)>,
}
