// codechi:test zut
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::load_parsed_config_with::load_parsed_config_with;
use super::project_config_test_support::cache_lock;

#[test]
fn timeless_sources_are_read_again_at_the_same_root() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-config/timeless");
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
        let files = MemoryFileSource::from_fixture(root, &fixture, None, true);
        assert_eq!(load_parsed_config_with(&files, root).include, expected, "{text}");
    }
}
