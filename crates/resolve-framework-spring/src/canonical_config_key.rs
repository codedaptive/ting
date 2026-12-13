//! Spring's relaxed binding key form (fork 4fdda779 src/resolution/frameworks/java.ts:524-529).

/// `key` lowercased with every `-` and `_` removed, so `cache-list`, `cacheList`, `cache_list` and `CACHE_LIST`
/// compare equal.
pub(crate) fn canonical_config_key(key: &str) -> String {
    key.to_lowercase().replace(['-', '_'], "")
}
