// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::cache_entry::CacheEntry;
use super::load_parsed_config_with::load_parsed_config_with;
use super::lock_config_cache::lock_config_cache;
use super::parsed_config::ParsedConfig;
use super::project_config_test_support::cache_lock;
use super::clear_project_config_cache;

#[test]
fn sources_with_matching_metadata_are_read_independently() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-config/timeless");
    lock_config_cache().insert(root.to_path_buf(), CacheEntry {
        mtime: 42,
        size: 18,
        config: ParsedConfig { include: vec!["disk/".into()], ..Default::default() },
    });
    for (text, expected) in [
        (r#"{"include":["a/"]}"#, ["a/"]),
        (r#"{"include":["b/"]}"#, ["b/"]),
    ] {
        let fixture = FileSourceFixture {
            files: vec![("ccting.json".into(), text.as_bytes().to_vec())],
            links: vec![],
            dirs: vec![],
            others: vec![],
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, Some(42), true);
        assert_eq!(load_parsed_config_with(&files, root).include, expected, "{text}");
    }
    clear_project_config_cache();
}
