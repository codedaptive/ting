// codechi:test zit

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempDir};
use crate::load_include_ignored_patterns;

mod integration {
    use super::*;

    #[test]
    fn a_missing_config_is_empty() {
        let dir = TempDir::new("ii-missing");
        assert!(load_include_ignored_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_missing_root_folder_is_empty() {
        let dir = TempDir::new("ii-no-root");
        assert!(load_include_ignored_patterns(&dir.path.join("not-there")).is_empty());
    }

    #[test]
    fn a_folder_at_the_config_path_is_empty() {
        let dir = TempDir::new("ii-dir-at-file");
        fs::create_dir(config_path(&dir.path)).unwrap();
        assert!(load_include_ignored_patterns(&dir.path).is_empty());
    }

    #[test]
    fn malformed_json_is_empty() {
        let dir = TempDir::new("ii-malformed");
        write_config(&dir.path, "{ not: valid json ");
        assert!(load_include_ignored_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_non_object_root_is_empty() {
        for text in ["[\"packages/\"]", "\"packages/\"", "null", "3"] {
            let dir = TempDir::new("ii-root");
            write_config(&dir.path, text);
            assert!(load_include_ignored_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn a_non_array_value_is_empty() {
        for text in [r#"{"includeIgnored": "packages/"}"#, r#"{"includeIgnored": {"a": "packages/"}}"#, r#"{"includeIgnored": null}"#, r#"{"includeIgnored": 7}"#] {
            let dir = TempDir::new("ii-field");
            write_config(&dir.path, text);
            assert!(load_include_ignored_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn non_string_and_blank_entries_are_dropped() {
        let dir = TempDir::new("ii-entries");
        write_config(&dir.path, r#"{"includeIgnored": [42, null, true, ["x"], {"a": 1}, "", "   ", "packages/"]}"#);
        assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["packages/"]));
    }

    #[test]
    fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
        let dir = TempDir::new("ii-order");
        write_config(&dir.path, r#"{"includeIgnored": ["  packages/  ", "services/", "packages/"]}"#);
        assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["packages/", "services/", "packages/"]));
    }

    #[test]
    fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
        let dir = TempDir::new("ii-js-trim");
        write_config(&dir.path, r#"{"includeIgnored": ["﻿packages/﻿", "\u0085packages/", "﻿", "\u0085", " vendor/"]}"#);
        assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["packages/", "\u{0085}packages/", "\u{0085}", "vendor/"]));
    }
}
