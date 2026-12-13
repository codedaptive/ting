//! `Memo`: a keyed cache behind a lock.

use std::collections::HashMap;
use std::sync::Mutex;

/// A cache from text keys to values, filled as answers are computed (the fork's `Map` memos). A poisoned lock reads as
/// a miss and writes nothing: the answer is recomputed. Read with `get`, filled with `put`.
#[derive(Debug)]
pub struct Memo<V> {
    pub(super) map: Mutex<HashMap<String, V>>,
}

impl<V> Default for Memo<V> {
    fn default() -> Self {
        Memo {
            map: Mutex::new(HashMap::new()),
        }
    }
}
