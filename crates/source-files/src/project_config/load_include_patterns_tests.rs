// codechi:test zit
//! `load_include_patterns`: the `include` list, validated (the fork's `extractInclude` and the JavaScript `trim`).

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempRoot};
use crate::load_include_patterns;

#[test]
#[ignore = "real temp dir"]
fn a_missing_config_is_empty() {
    let dir = TempRoot::new("include-missing");
    assert!(load_include_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_missing_root_folder_is_empty() {
    let dir = TempRoot::new("include-no-root");
    assert!(load_include_patterns(&dir.path.join("not-there")).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_folder_at_the_config_path_is_empty() {
    let dir = TempRoot::new("include-dir-at-file");
    fs::create_dir(config_path(&dir.path)).unwrap();
    assert!(load_include_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn malformed_json_is_empty() {
    let dir = TempRoot::new("include-malformed");
    write_config(&dir.path, "{ not: valid json ");
    assert!(load_include_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_non_object_root_is_empty() {
    for text in ["[\"Tools/\"]", "\"Tools/\"", "null", "3"] {
        let dir = TempRoot::new("include-root");
        write_config(&dir.path, text);
        assert!(load_include_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn a_non_array_value_is_empty() {
    for text in [r#"{"include": "Tools/"}"#, r#"{"include": {"a": "Tools/"}}"#, r#"{"include": null}"#, r#"{"include": 7}"#] {
        let dir = TempRoot::new("include-field");
        write_config(&dir.path, text);
        assert!(load_include_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn non_string_and_blank_entries_are_dropped() {
    let dir = TempRoot::new("include-entries");
    write_config(&dir.path, r#"{"include": [42, null, true, ["x"], {"a": 1}, "", "   ", "Tools/"]}"#);
    assert_eq!(load_include_patterns(&dir.path), strings(&["Tools/"]));
}

#[test]
#[ignore = "real temp dir"]
fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
    let dir = TempRoot::new("include-order");
    write_config(&dir.path, r#"{"include": ["  b/  ", "a/", "b/"]}"#);
    assert_eq!(load_include_patterns(&dir.path), strings(&["b/", "a/", "b/"]));
}

#[test]
#[ignore = "real temp dir"]
fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
    let dir = TempRoot::new("include-js-trim");
    write_config(&dir.path, r#"{"include": ["﻿Tools/﻿", "\u0085Tools/", "﻿", "\u0085", " Local/"]}"#);
    assert_eq!(load_include_patterns(&dir.path), strings(&["Tools/", "\u{0085}Tools/", "\u{0085}", "Local/"]));
}
