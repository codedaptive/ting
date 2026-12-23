// codechi:test zut
use std::io::ErrorKind::InvalidInput;
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::add_include_ignored_patterns_with;
use super::project_config_test_support::cache_lock;

#[test]
fn add_include_ignored_patterns_with_reads_the_supplied_source_before_writing() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-config/root");
    for (name, others, dirs) in [
        ("not a file", vec!["ccting.json".into()], vec![]),
        ("directory", vec![], vec!["ccting.json".into()]),
    ] {
        let fixture = FileSourceFixture {
            files: vec![],
            links: vec![],
            dirs,
            others,
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, Some(42), true);
        let err = add_include_ignored_patterns_with(&files, root, &["b/".into()]).expect_err(name);
        assert_eq!(err.kind(), InvalidInput, "{name}");
        assert!(err.to_string().contains("/nonexistent-tessera-config/root/ccting.json"), "{name}: {err}");
    }
}
