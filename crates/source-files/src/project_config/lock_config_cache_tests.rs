// codechi:test zit
use super::cache_entry::CacheEntry;
use super::lock_config_cache::lock_config_cache;
use super::parsed_config::ParsedConfig;
use super::project_config_test_support::{cache_lock, strings, TempRoot};

#[test]
#[ignore = "real temp dir and threads"]
fn the_same_map_is_shared_across_threads() {
    let _guard = cache_lock();
    let dir = TempRoot::new("lock-shared");
    lock_config_cache().insert(dir.path.clone(), CacheEntry {
        mtime: std::time::SystemTime::UNIX_EPOCH,
        config: ParsedConfig { include: strings(&["x/"]), ..Default::default() },
    });
    std::thread::scope(|scope| {
        scope.spawn(|| assert_eq!(lock_config_cache().get(&dir.path).unwrap().config.include, strings(&["x/"])))
            .join().unwrap();
    });
    lock_config_cache().remove(&dir.path);
}
