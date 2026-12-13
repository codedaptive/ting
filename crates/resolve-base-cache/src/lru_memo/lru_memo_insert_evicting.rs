//! `LruMemo::insert_evicting`.

use super::lru_memo::LruMemo;
use super::lru_memo_slot::Slot;
use std::sync::Arc;

impl<V> LruMemo<V> {
    /// Remembers `value` for `key` as the most recently used entry, replacing an earlier answer;
    /// when that makes the memo hold more than its capacity, the least recently used entry goes and
    /// is handed back with its key. A capacity of 0 keeps nothing and hands back nothing.
    pub(crate) fn insert_evicting(&mut self, key: &str, value: V) -> Option<(Arc<str>, V)> {
        if self.capacity == 0 {
            return None;
        }
        self.clock += 1;
        let stamp = self.clock;
        if let Some(slot) = self.entries.get_mut(key) {
            slot.value = value;
            slot.stamp = stamp;
            let key = Arc::clone(&slot.key);
            self.log_use(stamp, key);
            return None;
        }
        let key: Arc<str> = Arc::from(key);
        let slot = Slot { value, stamp, key: Arc::clone(&key) };
        self.entries.insert(Arc::clone(&key), slot);
        self.log_use(stamp, key);
        if self.entries.len() > self.capacity {
            return self.evict_oldest();
        }
        None
    }

    /// Removes and hands back the least recently used entry: the first log line whose stamp is
    /// still its entry's.
    fn evict_oldest(&mut self) -> Option<(Arc<str>, V)> {
        while let Some((stamp, key)) = self.log.pop_front() {
            if self.entries.get(&key).is_some_and(|slot| slot.stamp == stamp) {
                return self.entries.remove(&key).map(|slot| (key, slot.value));
            }
        }
        None
    }
}
