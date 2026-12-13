//! `Slot`: one entry of an `LruMemo`.

use std::sync::Arc;

/// One remembered answer, its latest use stamp, and its key (shared with `entries` and `log`, so a
/// use pushes the key to `log` without a second lookup or a copy of the text).
#[derive(Debug)]
pub(super) struct Slot<V> {
    pub(super) value: V,
    pub(super) stamp: u64,
    pub(super) key: Arc<str>,
}
