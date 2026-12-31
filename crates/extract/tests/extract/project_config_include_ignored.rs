// codechi:test rit
//! `ccting.json` `includeIgnored` (the fork's `include-ignored-config.test.ts`): validated patterns for opting
//! gitignored folders into embedded-repo discovery, and the explicit opt-in writer. Every writer test takes the cache
//! lock, because a write clears the process-wide cache.

use std::fs;
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};
use ::source_files::add_include_ignored_patterns;
use ::source_files::load_extension_overrides;
use ::source_files::load_include_ignored_patterns;
use ::source_files::test_support::{cache_lock, config_path, set_mtime, strings, write_config};

use crate::discovery_support::temp_tree;
use crate::project_config_support::{read_config, write_json};

#[test]
fn the_includeignored_loader_is_empty_without_a_config() {
    let dir = temp_tree("ii-loader-empty");
    assert!(load_include_ignored_patterns(&dir.root).is_empty());
}

#[test]
fn the_includeignored_loader_loads_a_well_formed_array() {
    let dir = temp_tree("ii-loader-array");
    write_json(&dir.root, &json!({"includeIgnored": ["packages/", "services/"]}));
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["packages/", "services/"]));
}

#[test]
fn the_includeignored_loader_trims_and_drops_blank_and_non_string_entries() {
    let dir = temp_tree("ii-loader-trim");
    write_json(&dir.root, &json!({"includeIgnored": ["  packages/  ", "", "   ", 42, null, "services/"]}));
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["packages/", "services/"]));
}

#[test]
fn the_includeignored_loader_ignores_a_non_array_value() {
    let dir = temp_tree("ii-loader-nonarray");
    write_json(&dir.root, &json!({"includeIgnored": "packages/"}));
    assert!(load_include_ignored_patterns(&dir.root).is_empty());
}

#[test]
fn the_includeignored_loader_ignores_malformed_json() {
    let dir = temp_tree("ii-loader-malformed");
    write_config(&dir.root, "{ not: valid json ");
    assert!(load_include_ignored_patterns(&dir.root).is_empty());
}

#[test]
fn the_includeignored_loader_is_empty_when_only_other_config_is_present() {
    let dir = temp_tree("ii-loader-absent");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript"}}));
    assert!(load_include_ignored_patterns(&dir.root).is_empty());
}

#[test]
fn the_includeignored_loader_shares_one_parse_with_extensions() {
    let dir = temp_tree("ii-loader-shared");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript"}, "includeIgnored": ["vendor/"]}));
    assert_eq!(load_extension_overrides(&dir.root).len(), 1);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["vendor/"]));
}

#[test]
fn the_includeignored_loader_picks_up_a_changed_config() {
    let dir = temp_tree("ii-loader-changed");
    write_json(&dir.root, &json!({"includeIgnored": ["packages/"]}));
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["packages/"]));

    write_json(&dir.root, &json!({"includeIgnored": ["services/"]}));
    set_mtime(&config_path(&dir.root), SystemTime::now() + Duration::from_secs(2));
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["services/"]));
}

#[test]
fn the_includeignored_loader_drops_the_patterns_when_the_config_is_removed() {
    let dir = temp_tree("ii-loader-removed");
    write_json(&dir.root, &json!({"includeIgnored": ["packages/"]}));
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["packages/"]));
    fs::remove_file(config_path(&dir.root)).unwrap();
    assert!(load_include_ignored_patterns(&dir.root).is_empty());
}

#[test]
fn the_writer_creates_a_missing_config() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-create");
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 2);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["mtc-a/", "mtc-b/"]));
}

#[test]
fn the_writer_merges_into_the_list_keeping_other_keys_and_de_duplicating() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-merge");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript"}, "includeIgnored": ["mtc-a/"]}));
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 1);
    let parsed: Value = serde_json::from_str(&read_config(&dir.root)).unwrap();
    assert_eq!(parsed["includeIgnored"], json!(["mtc-a/", "mtc-b/"]));
    assert_eq!(parsed["extensions"], json!({".foo": "typescript"}));
}

#[test]
fn the_writer_is_idempotent() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-idempotent");
    add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).unwrap();
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).unwrap(), 0);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["mtc-a/"]));
}

#[test]
fn the_writer_refuses_a_non_array_includeignored_value_and_leaves_it_intact() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-nonarray");
    let text = r#"{"includeIgnored": "oops"}"#;
    write_config(&dir.root, text);
    let err = add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(fs::read(config_path(&dir.root)).unwrap(), text.as_bytes());
}

#[test]
fn the_writer_refuses_a_malformed_config_and_leaves_it_intact() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-malformed");
    let bad = "{ not: valid json ";
    write_config(&dir.root, bad);
    assert!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).is_err());
    assert_eq!(fs::read_to_string(config_path(&dir.root)).unwrap(), bad);
}

#[test]
fn the_writer_writes_pretty_json_with_a_trailing_newline() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-pretty");
    add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).unwrap();
    let raw = read_config(&dir.root);
    assert!(raw.ends_with('\n'));
    assert!(raw.contains("\n  \"includeIgnored\""), "{raw}");
}
