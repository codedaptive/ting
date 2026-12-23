// codechi:test zut
use std::io::ErrorKind::{InvalidData, NotFound};
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};

use super::add_include_ignored_patterns_with;
use super::project_config_test_support::cache_lock;

#[test]
fn add_include_ignored_patterns_with_reads_the_supplied_source_before_writing() {
    let _guard = cache_lock();
    let root = Path::new("/nonexistent-tessera-config/root");
    for (name, text, others, dirs, expected) in [
        ("absent", None, vec![], vec![], Err(NotFound)),
        ("existing", Some(r#"{"includeIgnored":["a/"]}"#), vec![], vec![], Err(NotFound)),
        ("refused", None, vec!["ccting.json".into()], vec![], Err(NotFound)),
        ("directory", None, vec![], vec!["ccting.json".into()], Err(NotFound)),
        ("malformed", Some("{bad"), vec![], vec![], Err(InvalidData)),
    ] {
        let fixture = FileSourceFixture {
            files: text.into_iter().map(|s| ("ccting.json".into(), s.as_bytes().to_vec())).collect(),
            links: vec![],
            dirs,
            others,
            unnamed: vec![],
            unnamed_links: vec![],
        };
        let files = MemoryFileSource::from_fixture(root, &fixture, Some(42), true);
        let result = add_include_ignored_patterns_with(&files, root, &["b/".into()]);
        assert_eq!(result.map_err(|err| err.kind()), expected, "{name}");
    }
}
