use std::fs;
use serde_json::{json, Value};
use source_files::{add_include_ignored_patterns, load_scan_config, load_include_ignored_patterns};
use source_model::ScanConfig;
use crate::discovery_support::temp_tree;
use crate::project_config_support::{cache_lock, config_path, read_config, strings, write_config, write_json};

#[test]
fn invalid_fields_and_malformed_json_give_no_overrides() {
    let _guard = cache_lock();
    for invalid in [r#"{"include":7,"exclude":false,"extensions":[],"includeIgnored":"bad"}"#, "{ broken"] {
        let dir = temp_tree("malformed");
        write_config(&dir.root, invalid);
        assert_eq!(load_scan_config(&dir.root), ScanConfig::default());
    }
}

#[test]
fn the_writer_merges_into_the_list_keeping_other_keys_and_de_duplicating() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-merge");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript"}, "includeIgnored": ["mtc-a/"]}));
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 1);
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 0);
    let raw = read_config(&dir.root);
    assert!(raw.ends_with('\n') && raw.contains("\n  \"includeIgnored\""), "{raw}");
    let parsed: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed["includeIgnored"], json!(["mtc-a/", "mtc-b/"]));
    assert_eq!(parsed["extensions"], json!({".foo": "typescript"}));
}

#[test]
fn the_writer_creates_a_missing_list_or_replaces_a_non_array() {
    let _guard = cache_lock();
    let dir = temp_tree("ii-writer-create");
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 2);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["mtc-a/", "mtc-b/"]));

    let dir = temp_tree("ii-writer-nonarray");
    write_json(&dir.root, &json!({"includeIgnored": "oops"}));
    assert_eq!(add_include_ignored_patterns(&dir.root, &strings(&["mtc-a/"])).unwrap(), 1);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["mtc-a/"]));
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
