// codechi:test zit
//! `load_deprioritize_patterns`: the `deprioritize` list, validated the same way as the other pattern lists (the fork's
//! `extractPatternList`, key `deprioritize`, and the JavaScript `trim`). The warning text is not pinned here.

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempRoot};
use crate::load_deprioritize_patterns;

#[test]
#[ignore = "real temp dir"]
fn a_missing_config_is_empty() {
    let dir = TempRoot::new("deprio-missing");
    assert!(load_deprioritize_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_missing_root_folder_is_empty() {
    let dir = TempRoot::new("deprio-no-root");
    assert!(load_deprioritize_patterns(&dir.path.join("not-there")).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_folder_at_the_config_path_is_empty() {
    let dir = TempRoot::new("deprio-dir-at-file");
    fs::create_dir(config_path(&dir.path)).unwrap();
    assert!(load_deprioritize_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn malformed_json_is_empty() {
    let dir = TempRoot::new("deprio-malformed");
    write_config(&dir.path, "{ not: valid json ");
    assert!(load_deprioritize_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_non_object_root_is_empty() {
    for text in ["[\"optional-skills/\"]", "\"optional-skills/\"", "null", "3"] {
        let dir = TempRoot::new("deprio-root");
        write_config(&dir.path, text);
        assert!(load_deprioritize_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn a_non_array_value_is_empty() {
    for text in [r#"{"deprioritize": "optional-skills/"}"#, r#"{"deprioritize": {"a": "x/"}}"#, r#"{"deprioritize": null}"#, r#"{"deprioritize": 7}"#] {
        let dir = TempRoot::new("deprio-field");
        write_config(&dir.path, text);
        assert!(load_deprioritize_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn non_string_and_blank_entries_are_dropped() {
    let dir = TempRoot::new("deprio-entries");
    write_config(&dir.path, r#"{"deprioritize": [42, null, true, ["x"], {"a": 1}, "", "   ", "optional-skills/"]}"#);
    assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["optional-skills/"]));
}

#[test]
#[ignore = "real temp dir"]
fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
    let dir = TempRoot::new("deprio-order");
    write_config(&dir.path, r#"{"deprioritize": ["  tools/gen  ", "scripts/", "tools/gen"]}"#);
    assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["tools/gen", "scripts/", "tools/gen"]));
}

#[test]
#[ignore = "real temp dir"]
fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
    let dir = TempRoot::new("deprio-js-trim");
    write_config(&dir.path, r#"{"deprioritize": ["﻿scripts/﻿", "\u0085scripts/", "﻿", "\u0085", " tools/"]}"#);
    assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["scripts/", "\u{0085}scripts/", "\u{0085}", "tools/"]));
}
