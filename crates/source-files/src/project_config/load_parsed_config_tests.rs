// codechi:test zit
use std::fs;

use super::load_parsed_config::load_parsed_config;
use super::parsed_config::ParsedConfig;
use super::project_config_test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config, TempRoot};
use crate::clear_project_config_cache;

#[test]
#[ignore = "real temp dir"]
fn even_an_invalid_snapshot_is_cached_until_mtime_changes_or_the_cache_is_cleared() {
    let _guard = cache_lock();
    let dir = TempRoot::new("parsed-invalid-cache");
    write_config(&dir.path, "bad");
    let pinned = mtime(&config_path(&dir.path));
    assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
    write_config(&dir.path, r#"{"include":["x/"],"deprioritize":["d/"]}"#);
    set_mtime(&config_path(&dir.path), pinned);
    assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
    clear_project_config_cache();
    assert_eq!(load_parsed_config(&dir.path).include, strings(&["x/"]));
    assert_eq!(load_parsed_config(&dir.path).deprioritize, strings(&["d/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_failed_stat_removes_the_stale_entry_even_if_recreated_at_the_same_time() {
    let _guard = cache_lock();
    let dir = TempRoot::new("parsed-stat-failure");
    write_config(&dir.path, r#"{"include":["a/"]}"#);
    let pinned = mtime(&config_path(&dir.path));
    assert_eq!(load_parsed_config(&dir.path).include, strings(&["a/"]));
    fs::remove_file(config_path(&dir.path)).unwrap();
    assert_eq!(load_parsed_config(&dir.path), ParsedConfig::default());
    write_config(&dir.path, r#"{"include":["b/"]}"#);
    set_mtime(&config_path(&dir.path), pinned);
    assert_eq!(load_parsed_config(&dir.path).include, strings(&["b/"]));
}
