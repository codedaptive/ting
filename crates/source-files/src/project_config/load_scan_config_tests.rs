// codechi:test zit

use crate::load_scan_config;
use crate::ScanConfig;
use ::shared::Language;

use super::project_config_test_support::{language_map, strings, write_config, TempDir};

mod integration {
    use super::*;

    #[test]
    fn a_missing_config_is_the_default_scan_config() {
        let dir = TempDir::new("scan-missing");
        assert_eq!(load_scan_config(&dir.path), ScanConfig::default());
    }

    #[test]
    fn a_malformed_config_is_the_default_scan_config() {
        let dir = TempDir::new("scan-malformed");
        write_config(&dir.path, "{ not: valid json ");
        assert_eq!(load_scan_config(&dir.path), ScanConfig::default());
    }

    #[test]
    fn each_field_comes_from_the_one_file() {
        let dir = TempDir::new("scan-fields");
        write_config(
            &dir.path,
            r#"{"include": ["Tools/"], "exclude": ["static/"], "includeIgnored": ["pkgs/"], "extensions": {".foo": "typescript"}, "deprioritize": ["optional/"]}"#,
        );
        assert_eq!(
            load_scan_config(&dir.path),
            ScanConfig {
                include: strings(&["Tools/"]),
                exclude: strings(&["static/"]),
                include_ignored: strings(&["pkgs/"]),
                overrides: language_map(&[(".foo", Language::Typescript)]),
                index_folder: crate::env_index_folder(),
            }
        );
    }

    #[test]
    fn invalid_entries_are_dropped_in_each_field() {
        let dir = TempDir::new("scan-invalid");
        write_config(
            &dir.path,
            r#"{"include": [42, "Tools/", ""], "exclude": "static/", "includeIgnored": ["  pkgs/  ", null], "extensions": {".bad": "pyhton", ".ok": "go"}}"#,
        );
        assert_eq!(
            load_scan_config(&dir.path),
            ScanConfig {
                include: strings(&["Tools/"]),
                exclude: Vec::new(),
                include_ignored: strings(&["pkgs/"]),
                overrides: language_map(&[(".ok", Language::Go)]),
                index_folder: crate::env_index_folder(),
            }
        );
    }
}
