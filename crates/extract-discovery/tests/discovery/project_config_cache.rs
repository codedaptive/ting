//! The process-wide, per-root, mtime-keyed config cache, through the public loaders: changed mtimes and an observed
//! removal trigger fresh reads, roots stay apart, one cached view serves every field, and an explicit clear rereads
//! at the same mtime. Returned values stay detached; readers see whole snapshots during atomic file replacements.
//! Every test holds the cache lock because stale-view checks depend on its contents. No test sleeps: mtimes are set.

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;
use ::source_files::clear_project_config_cache;
use ::source_files::load_extension_overrides;
use ::source_files::load_exclude_patterns;
use ::source_files::load_include_ignored_patterns;
use ::source_files::load_include_patterns;
use ::source_files::load_scan_config;
use ::shared_model::ScanConfig;
use ::shared_model::Language;

use crate::discovery_support::temp_tree;
use crate::project_config_support::{
    cache_lock, config_path, language_map, mtime, set_mtime, strings, write_config, write_json,
};

#[test]
fn a_rewrite_at_a_new_mtime_is_read_again_for_every_field() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-new-mtime");
    let root = dir.root.as_path();
    assert_eq!(load_scan_config(root), ScanConfig::default());
    write_json(root, &json!({
        "extensions": {".foo": "typescript"}, "include": [" A/ ", "", false, "Local/**"],
        "exclude": [" static/ ", " ", 42, "vendor/"], "includeIgnored": [" pkgs/ ", null, "", "services/"],
    }));
    assert_eq!(load_include_patterns(root), ["A/", "Local/**"]);
    assert_eq!(load_exclude_patterns(root), ["static/", "vendor/"]);
    assert_eq!(load_include_ignored_patterns(root), ["pkgs/", "services/"]);

    write_json(root, &json!({
        "extensions": {".foo": "go"}, "include": ["B/"], "exclude": ["assets/"], "includeIgnored": ["repos/"],
    }));
    set_mtime(&config_path(root), SystemTime::now() + Duration::from_secs(5));
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Go)]));
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
    assert_eq!(load_exclude_patterns(root), ["assets/"]);
    assert_eq!(load_include_ignored_patterns(root), ["repos/"]);

    fs::remove_file(config_path(root)).unwrap();
    assert!(load_exclude_patterns(root).is_empty());
    assert!(load_include_ignored_patterns(root).is_empty());
}

#[test]
fn a_config_removed_and_recreated_at_the_old_mtime_is_read_fresh() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-recreate");
    let root = dir.root.as_path();
    write_json(root, &json!({"include": ["A/"]}));
    let pinned = mtime(&config_path(root));
    let before = load_include_patterns(root);
    assert_eq!(before, strings(&["A/"]));

    fs::remove_file(config_path(root)).unwrap();
    assert!(load_include_patterns(root).is_empty());

    write_json(root, &json!({"include": ["B/"]}));
    set_mtime(&config_path(root), pinned);
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
}

#[test]
fn two_roots_with_the_same_mtime_keep_their_own_config() {
    let _guard = cache_lock();
    let first = temp_tree("cache-iso-a");
    let second = temp_tree("cache-iso-b");
    write_json(&first.root, &json!({"include": ["A/"]}));
    write_json(&second.root, &json!({"include": ["B/"]}));
    let when = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    set_mtime(&config_path(&first.root), when);
    set_mtime(&config_path(&second.root), when);
    assert_eq!(load_include_patterns(&first.root), strings(&["A/"]));
    assert_eq!(load_include_patterns(&second.root), strings(&["B/"]));
}

#[test]
fn cache_clear_reloads_all_fields_without_mutating_previous_snapshots() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-shared-view");
    let root = dir.root.as_path();
    write_json(root, &json!({"extensions": {".foo": "typescript"}, "include": ["A/"]}));
    let pinned = mtime(&config_path(root));
    let before = load_include_patterns(root);
    assert_eq!(before, strings(&["A/"]));

    write_json(root, &json!({"extensions": {".foo": "go"}, "include": ["B/"]}));
    set_mtime(&config_path(root), pinned);
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Typescript)]));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));
    clear_project_config_cache();
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Go)]));
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
    assert_eq!(before, strings(&["A/"]));
}

mod concurrency;
