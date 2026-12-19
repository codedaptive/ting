// codechi:test zit
//! `load_exclude_patterns`: the `exclude` list, validated (the fork's `extractExclude` and the JavaScript `trim`).

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempRoot};
use crate::load_exclude_patterns;

#[test]
#[ignore = "real temp dir"]
fn a_missing_config_is_empty() {
    let dir = TempRoot::new("exclude-missing");
    assert!(load_exclude_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_missing_root_folder_is_empty() {
    let dir = TempRoot::new("exclude-no-root");
    assert!(load_exclude_patterns(&dir.path.join("not-there")).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_folder_at_the_config_path_is_empty() {
    let dir = TempRoot::new("exclude-dir-at-file");
    fs::create_dir(config_path(&dir.path)).unwrap();
    assert!(load_exclude_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn malformed_json_is_empty() {
    let dir = TempRoot::new("exclude-malformed");
    write_config(&dir.path, "{ not: valid json ");
    assert!(load_exclude_patterns(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_non_object_root_is_empty() {
    for text in ["[\"static/\"]", "\"static/\"", "null", "3"] {
        let dir = TempRoot::new("exclude-root");
        write_config(&dir.path, text);
        assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn a_non_array_value_is_empty() {
    for text in [r#"{"exclude": "static/"}"#, r#"{"exclude": {"a": "static/"}}"#, r#"{"exclude": null}"#, r#"{"exclude": 7}"#] {
        let dir = TempRoot::new("exclude-field");
        write_config(&dir.path, text);
        assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn non_string_and_blank_entries_are_dropped() {
    let dir = TempRoot::new("exclude-entries");
    write_config(&dir.path, r#"{"exclude": [42, null, true, ["x"], {"a": 1}, "", "   ", "static/"]}"#);
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/"]));
}

#[test]
#[ignore = "real temp dir"]
fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
    let dir = TempRoot::new("exclude-order");
    write_config(&dir.path, r#"{"exclude": ["  static/  ", "**/vendor/**", "static/"]}"#);
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/", "**/vendor/**", "static/"]));
}

#[test]
#[ignore = "real temp dir"]
fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
    let dir = TempRoot::new("exclude-js-trim");
    write_config(&dir.path, r#"{"exclude": ["﻿static/﻿", "\u0085static/", "﻿", "\u0085", " vendor/"]}"#);
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/", "\u{0085}static/", "\u{0085}", "vendor/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_lone_surrogate_escape_in_an_unrelated_value_keeps_the_exclude() {
    let dir = TempRoot::new("exclude-surrogate");
    write_config(&dir.path, r#"{"exclude":["vendor/"],"unrelated":"\ud800"}"#);
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["vendor/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_deeply_nested_valid_unrelated_value_keeps_the_exclude() {
    let dir = TempRoot::new("exclude-deep");
    let deep = format!("{}{}", "[".repeat(512), "]".repeat(512));
    write_config(&dir.path, &format!(r#"{{"exclude":["vendor/"],"unrelated":{deep}}}"#));
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["vendor/"]));
}

// Strict JSON rejects comments, trailing commas and missing commas rather than loading the exclude list.
#[test]
#[ignore = "real temp dir"]
fn json_with_comments_or_comma_mistakes_stays_rejected() {
    for text in [
        "{\"exclude\":[\"vendor/\"], // note\n\"x\":1}",
        "{\"exclude\":[\"vendor/\"] /* note */}",
        "{\"exclude\":[\"vendor/\"],}",
        "{\"exclude\":[\"vendor/\"] \"x\":1}",
    ] {
        let dir = TempRoot::new("exclude-invalid");
        write_config(&dir.path, text);
        assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
    }
}
