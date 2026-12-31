// codechi:test zit

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempDir};
use crate::load_exclude_patterns;

mod integration {
    use super::*;

    #[test]
    fn a_missing_config_is_empty() {
        let dir = TempDir::new("exclude-missing");
        assert!(load_exclude_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_missing_root_folder_is_empty() {
        let dir = TempDir::new("exclude-no-root");
        assert!(load_exclude_patterns(&dir.path.join("not-there")).is_empty());
    }

    #[test]
    fn a_folder_at_the_config_path_is_empty() {
        let dir = TempDir::new("exclude-dir-at-file");
        fs::create_dir(config_path(&dir.path)).unwrap();
        assert!(load_exclude_patterns(&dir.path).is_empty());
    }

    #[test]
    fn malformed_json_is_empty() {
        let dir = TempDir::new("exclude-malformed");
        write_config(&dir.path, "{ not: valid json ");
        assert!(load_exclude_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_non_object_root_is_empty() {
        for text in ["[\"static/\"]", "\"static/\"", "null", "3"] {
            let dir = TempDir::new("exclude-root");
            write_config(&dir.path, text);
            assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn a_non_array_value_is_empty() {
        for text in [r#"{"exclude": "static/"}"#, r#"{"exclude": {"a": "static/"}}"#, r#"{"exclude": null}"#, r#"{"exclude": 7}"#] {
            let dir = TempDir::new("exclude-field");
            write_config(&dir.path, text);
            assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn non_string_and_blank_entries_are_dropped() {
        let dir = TempDir::new("exclude-entries");
        write_config(&dir.path, r#"{"exclude": [42, null, true, ["x"], {"a": 1}, "", "   ", "static/"]}"#);
        assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/"]));
    }

    #[test]
    fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
        let dir = TempDir::new("exclude-order");
        write_config(&dir.path, r#"{"exclude": ["  static/  ", "**/vendor/**", "static/"]}"#);
        assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/", "**/vendor/**", "static/"]));
    }

    #[test]
    fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
        let dir = TempDir::new("exclude-js-trim");
        write_config(&dir.path, r#"{"exclude": ["﻿static/﻿", "\u0085static/", "﻿", "\u0085", " vendor/"]}"#);
        assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/", "\u{0085}static/", "\u{0085}", "vendor/"]));
    }

    #[test]
    fn a_lone_surrogate_escape_in_an_unrelated_value_keeps_the_exclude() {
        let dir = TempDir::new("exclude-surrogate");
        write_config(&dir.path, r#"{"exclude":["vendor/"],"unrelated":"\ud800"}"#);
        assert_eq!(load_exclude_patterns(&dir.path), strings(&["vendor/"]));
    }

    #[test]
    fn a_deeply_nested_valid_unrelated_value_keeps_the_exclude() {
        let dir = TempDir::new("exclude-deep");
        let deep = format!("{}{}", "[".repeat(512), "]".repeat(512));
        write_config(&dir.path, &format!(r#"{{"exclude":["vendor/"],"unrelated":{deep}}}"#));
        assert_eq!(load_exclude_patterns(&dir.path), strings(&["vendor/"]));
    }

    #[test]
    fn json_with_comments_or_comma_mistakes_stays_rejected() {
        for text in [
            "{\"exclude\":[\"vendor/\"], // note\n\"x\":1}",
            "{\"exclude\":[\"vendor/\"] /* note */}",
            "{\"exclude\":[\"vendor/\"],}",
            "{\"exclude\":[\"vendor/\"] \"x\":1}",
        ] {
            let dir = TempDir::new("exclude-invalid");
            write_config(&dir.path, text);
            assert!(load_exclude_patterns(&dir.path).is_empty(), "{text}");
        }
    }
}
