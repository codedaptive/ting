// codechi:test zit
//! `clear_project_config_cache`: forgetting the cached view. Each test takes the cache lock, because it depends on what
//! the cache holds and other tests clear it.

use std::time::{Duration, SystemTime};

use super::project_config_test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config, TempRoot};
use crate::clear_project_config_cache;
use crate::load_include_patterns;

#[test]
#[ignore = "real temp dir"]
fn clearing_rereads_a_config_rewritten_at_the_same_mtime() {
    let _guard = cache_lock();
    let dir = TempRoot::new("clear-same-mtime");
    write_config(&dir.path, r#"{"include": ["A/"]}"#);
    let pinned = mtime(&config_path(&dir.path));
    assert_eq!(load_include_patterns(&dir.path), strings(&["A/"]));

    write_config(&dir.path, r#"{"include": ["B/"]}"#);
    set_mtime(&config_path(&dir.path), pinned);
    assert_eq!(load_include_patterns(&dir.path), strings(&["A/"]));

    clear_project_config_cache();
    assert_eq!(load_include_patterns(&dir.path), strings(&["B/"]));
}

#[test]
#[ignore = "real temp dir"]
fn clearing_an_empty_cache_is_a_no_op() {
    let _guard = cache_lock();
    clear_project_config_cache();
    clear_project_config_cache();
    let dir = TempRoot::new("clear-empty");
    write_config(&dir.path, r#"{"include": ["A/"]}"#);
    set_mtime(&config_path(&dir.path), SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000));
    assert_eq!(load_include_patterns(&dir.path), strings(&["A/"]));
}
