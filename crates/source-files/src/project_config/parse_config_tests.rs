// codechi:test zit
use std::fs;

use crate::{DiskFileSource, ProjectWatch};

use super::parse_config::parse_config;
use super::parsed_config::ParsedConfig;
use super::project_config_test_support::{config_path, language_map, strings, write_config, TempDir};
use ::shared::Language;

mod integration {
    use super::*;

    #[test]
    fn validates_all_six_fields_from_one_file() {
        let dir = TempDir::new("parse-fields");
        write_config(&dir.path, r#"{"extensions":{"foo":"lua"},"includeIgnored":[" a/ "],"exclude":[" b/ "],"include":[" c/ "],"deprioritize":[" d/ "],"watch":"vcs"}"#);
        assert_eq!(parse_config(&DiskFileSource, &config_path(&dir.path)), ParsedConfig {
            extensions: language_map(&[(".foo", Language::Lua)]),
            include_ignored: strings(&["a/"]), exclude: strings(&["b/"]),
            include: strings(&["c/"]), deprioritize: strings(&["d/"]),
            watch: ProjectWatch::Vcs,
        });
    }

    #[test]
    fn missing_unreadable_malformed_and_non_object_files_are_empty() {
        let dir = TempDir::new("parse-defaults");
        assert_eq!(parse_config(&DiskFileSource, &config_path(&dir.path)), ParsedConfig::default());
        assert_eq!(parse_config(&DiskFileSource, &dir.path), ParsedConfig::default());
        for text in ["{bad", "null", "42", "[]"] {
            write_config(&dir.path, text);
            assert_eq!(parse_config(&DiskFileSource, &config_path(&dir.path)), ParsedConfig::default());
        }
    }

    #[test]
    fn invalid_utf8_is_replaced_as_in_nodes_utf8_read() {
        let dir = TempDir::new("parse-utf8");
        fs::write(config_path(&dir.path), b"{\"include\":[\"\xff/\"]}").unwrap();
        assert_eq!(parse_config(&DiskFileSource, &config_path(&dir.path)).include, strings(&["\u{fffd}/"]));
    }
}
