use std::collections::HashMap;
use std::sync::{PoisonError, RwLock};

const CACHE_SHARDS: usize = 64;

pub(super) struct ShardedCache<V> {
    shards: [RwLock<HashMap<String, V>>; CACHE_SHARDS],
}

impl<V: Clone> ShardedCache<V> {
    pub(super) fn new() -> Self {
        Self {
            shards: std::array::from_fn(|_| RwLock::default()),
        }
    }

    fn shard_of(&self, key: &str) -> &RwLock<HashMap<String, V>> {
        let mut hash = 0x25_u8;
        for byte in key.bytes() {
            hash = (hash ^ byte).wrapping_mul(0xb3);
        }
        &self.shards[usize::from(hash) % CACHE_SHARDS]
    }

    pub(super) fn get(&self, key: &str) -> Option<V> {
        self.shard_of(key)
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()
    }

    pub(super) fn insert(&self, key: &str, value: V) {
        self.shard_of(key)
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_owned(), value);
    }

    pub(super) fn cached(&self, key: &str, load: impl FnOnce() -> V) -> V {
        self.get(key).unwrap_or_else(|| {
            let value = load();
            self.insert(key, value.clone());
            value
        })
    }
}
