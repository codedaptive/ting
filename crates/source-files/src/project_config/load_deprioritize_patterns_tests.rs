// codechi:test zit

use std::fs;

use super::project_config_test_support::{config_path, strings, write_config, TempDir};
use crate::load_deprioritize_patterns;

mod integration {
    use super::*;

    #[test]
    fn a_missing_config_is_empty() {
        let dir = TempDir::new("deprio-missing");
        assert!(load_deprioritize_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_missing_root_folder_is_empty() {
        let dir = TempDir::new("deprio-no-root");
        assert!(load_deprioritize_patterns(&dir.path.join("not-there")).is_empty());
    }

    #[test]
    fn a_folder_at_the_config_path_is_empty() {
        let dir = TempDir::new("deprio-dir-at-file");
        fs::create_dir(config_path(&dir.path)).unwrap();
        assert!(load_deprioritize_patterns(&dir.path).is_empty());
    }

    #[test]
    fn malformed_json_is_empty() {
        let dir = TempDir::new("deprio-malformed");
        write_config(&dir.path, "{ not: valid json ");
        assert!(load_deprioritize_patterns(&dir.path).is_empty());
    }

    #[test]
    fn a_non_object_root_is_empty() {
        for text in ["[\"optional-skills/\"]", "\"optional-skills/\"", "null", "3"] {
            let dir = TempDir::new("deprio-root");
            write_config(&dir.path, text);
            assert!(load_deprioritize_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn a_non_array_value_is_empty() {
        for text in [r#"{"deprioritize": "optional-skills/"}"#, r#"{"deprioritize": {"a": "x/"}}"#, r#"{"deprioritize": null}"#, r#"{"deprioritize": 7}"#] {
            let dir = TempDir::new("deprio-field");
            write_config(&dir.path, text);
            assert!(load_deprioritize_patterns(&dir.path).is_empty(), "{text}");
        }
    }

    #[test]
    fn non_string_and_blank_entries_are_dropped() {
        let dir = TempDir::new("deprio-entries");
        write_config(&dir.path, r#"{"deprioritize": [42, null, true, ["x"], {"a": 1}, "", "   ", "optional-skills/"]}"#);
        assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["optional-skills/"]));
    }

    #[test]
    fn entries_are_trimmed_and_keep_their_order_and_duplicates() {
        let dir = TempDir::new("deprio-order");
        write_config(&dir.path, r#"{"deprioritize": ["  tools/gen  ", "scripts/", "tools/gen"]}"#);
        assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["tools/gen", "scripts/", "tools/gen"]));
    }

    #[test]
    fn javascript_trim_drops_byte_order_marks_and_keeps_a_next_line() {
        let dir = TempDir::new("deprio-js-trim");
        write_config(&dir.path, r#"{"deprioritize": ["﻿scripts/﻿", "\u0085scripts/", "﻿", "\u0085", " tools/"]}"#);
        assert_eq!(load_deprioritize_patterns(&dir.path), strings(&["scripts/", "\u{0085}scripts/", "\u{0085}", "tools/"]));
    }
}
