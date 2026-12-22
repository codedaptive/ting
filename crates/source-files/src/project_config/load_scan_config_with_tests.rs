// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;

use super::project_config_test_support::{cache_lock, language_map, strings};
use crate::{load_scan_config_with, ScanConfig};

#[test]
fn scan_settings_come_from_the_supplied_source() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-config/root");
    for (text, expected) in [
        (
            Some(r#"{"include":["src/"],"exclude":["out/"],"includeIgnored":["pkgs/"],"extensions":{"foo":"lua"}}"#),
            ScanConfig {
                include: strings(&["src/"]),
                exclude: strings(&["out/"]),
                include_ignored: strings(&["pkgs/"]),
                overrides: language_map(&[(".foo", Language::Lua)]),
                ..ScanConfig::default()
            },
        ),
        (None, ScanConfig::default()),
        (Some("{bad"), ScanConfig::default()),
    ] {
        let fixture = FileSourceFixture {
            files: text.into_iter().map(|s| ("ccting.json".into(), s.as_bytes().to_vec())).collect(),
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, Some(42), true);
        assert_eq!(load_scan_config_with(&files, root), expected, "{text:?}");
    }
}
