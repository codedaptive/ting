use super::sharded_cache::ShardedCache;
#[test]
fn cached_distinguishes_negative_hits_from_misses() {
    let cache = ShardedCache::new();
    for (key, result) in [("missing", None), ("found", Some(42))] {
        assert_eq!(cache.get(key), None);
        cache.cached(key, || result);
        assert_eq!(cache.cached(key, || Some(0)), result);
    }
}
