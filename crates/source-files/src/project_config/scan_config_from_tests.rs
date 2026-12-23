// codechi:test zut
use std::collections::HashMap;

use shared::Language;

use super::parsed_config::ParsedConfig;
use super::scan_config_from::scan_config_from;
use super::ProjectWatch;
use crate::ScanConfig;

#[test]
fn scan_config_from_maps_project_settings() {
    for (parsed, expected) in [(
        ParsedConfig {
            include: vec!["src/".into()],
            exclude: vec!["vendor/".into()],
            include_ignored: vec!["generated/".into()],
            extensions: HashMap::from([(".custom".into(), Language::Rust)]),
            deprioritize: vec!["low/".into()],
            watch: ProjectWatch::Auto,
        },
        ScanConfig {
            include: vec!["src/".into()],
            exclude: vec!["vendor/".into()],
            include_ignored: vec!["generated/".into()],
            overrides: HashMap::from([(".custom".into(), Language::Rust)]),
            index_folder: ".custom-index".into(),
        },
    )] {
        assert_eq!(scan_config_from(parsed, ".custom-index".into()), expected);
    }
}
