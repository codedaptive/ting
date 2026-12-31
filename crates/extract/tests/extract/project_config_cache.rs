// codechi:test rit
//! The process-wide, per-root, mtime-keyed config cache, through the public loaders: changed mtimes and an observed
//! removal trigger fresh reads, roots stay apart, one cached view serves every field, and an explicit clear rereads
//! at the same mtime. Returned values stay detached; readers see whole snapshots during atomic file replacements.
//! Every test holds the cache lock because stale-view checks depend on its contents. No test sleeps: mtimes are set.

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;
use ::source_files::clear_project_config_cache;
use ::source_files::load_extension_overrides;
use ::source_files::load_include_patterns;
use ::source_files::load_scan_config;
use ::source_files::test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config};
use ::source_files::ScanConfig;
use ::shared::Language;

use crate::discovery_support::temp_tree;
use crate::project_config_support::{language_map, write_json};

#[test]
fn a_rewrite_at_a_new_mtime_is_read_again_for_every_field() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-new-mtime");
    let root = dir.root.as_path();
    write_json(root, &json!({"extensions": {".foo": "typescript"}, "include": ["A/"]}));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));

    write_json(root, &json!({"extensions": {".foo": "go"}, "include": ["B/"]}));
    set_mtime(&config_path(root), SystemTime::now() + Duration::from_secs(5));
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Go)]));
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
}

#[test]
fn a_config_removed_and_recreated_at_the_old_mtime_is_read_fresh() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-recreate");
    let root = dir.root.as_path();
    write_json(root, &json!({"include": ["A/"]}));
    let pinned = mtime(&config_path(root));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));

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
fn one_cached_view_serves_every_field_until_the_file_changes() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-shared-view");
    let root = dir.root.as_path();
    write_json(root, &json!({"extensions": {".foo": "typescript"}, "include": ["A/"]}));
    let pinned = mtime(&config_path(root));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));

    write_json(root, &json!({"extensions": {".foo": "javascript"}, "include": ["B/"]}));
    set_mtime(&config_path(root), pinned);
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Typescript)]));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));
}

#[test]
fn clearing_the_cache_rereads_every_field_at_the_same_mtime() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-clear-fields");
    let root = dir.root.as_path();
    write_json(root, &json!({"extensions": {".foo": "typescript"}, "include": ["A/"]}));
    let pinned = mtime(&config_path(root));
    assert_eq!(load_include_patterns(root), strings(&["A/"]));

    write_json(root, &json!({"extensions": {".foo": "javascript"}, "include": ["B/"]}));
    set_mtime(&config_path(root), pinned);
    clear_project_config_cache();
    assert_eq!(load_extension_overrides(root), language_map(&[(".foo", Language::Javascript)]));
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
}

#[test]
fn values_handed_out_are_not_changed_by_a_later_reload() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-detached");
    let root = dir.root.as_path();
    write_json(root, &json!({"include": ["A/"]}));
    let before = load_include_patterns(root);

    write_json(root, &json!({"include": ["B/"]}));
    clear_project_config_cache();
    assert_eq!(before, strings(&["A/"]));
    assert_eq!(load_include_patterns(root), strings(&["B/"]));
}

#[test]
fn concurrent_readers_all_see_the_same_config() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-readers");
    let root = dir.root.as_path();
    write_json(
        root,
        &json!({
            "include": ["Tools/"],
            "exclude": ["static/"],
            "includeIgnored": ["pkgs/"],
            "extensions": {".foo": "typescript"},
        }),
    );
    let expected = ScanConfig {
        include: strings(&["Tools/"]),
        exclude: strings(&["static/"]),
        include_ignored: strings(&["pkgs/"]),
        overrides: language_map(&[(".foo", Language::Typescript)]),
        ..Default::default()
    };
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..200 {
                    assert_eq!(load_scan_config(root), expected);
                }
            });
        }
    });
}

#[test]
fn a_reader_during_rewrites_sees_one_whole_config_never_a_mix() {
    let _guard = cache_lock();
    let dir = temp_tree("cache-mix");
    let root = dir.root.as_path();
    let first = r#"{"include": ["A/"], "exclude": ["a-out/"]}"#;
    let second = r#"{"include": ["B/"], "exclude": ["b-out/"], "extensions": {".bb": "rust"}}"#;
    write_config(root, first);
    let view_a = ScanConfig { include: strings(&["A/"]), exclude: strings(&["a-out/"]), ..Default::default() };
    let view_b = ScanConfig {
        include: strings(&["B/"]),
        exclude: strings(&["b-out/"]),
        overrides: language_map(&[(".bb", Language::Rust)]),
        ..Default::default()
    };
    let base = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let temp = root.join("ccting-rewrite.tmp");
    std::thread::scope(|scope| {
        let readers: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| (0..300).map(|_| load_scan_config(root)).collect::<Vec<ScanConfig>>()))
            .collect();
        for step in 1..=300u64 {
            let text = if step % 2 == 0 { first } else { second };
            fs::write(&temp, text).unwrap();
            set_mtime(&temp, base + Duration::from_secs(step));
            fs::rename(&temp, config_path(root)).unwrap();
        }
        for reader in readers {
            for seen in reader.join().unwrap() {
                assert!(seen == view_a || seen == view_b, "a mixed view: {seen:?}");
            }
        }
    });
    assert_eq!(load_scan_config(root), view_a);
}
