// codechi:test zut
use super::searchable_paths::searchable_paths;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::path::Path;

#[test]
fn searchable_paths_takes_a_path_only_the_file_source_holds() {
    let fixture = FileSourceFixture {
        files: vec![("outside/b.rs".into(), b"fn b() {}".to_vec())],
        links: vec![],
        dirs: vec![],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let files = MemoryFileSource::from_fixture(Path::new("/repo"), &fixture, None, false);
    let result = searchable_paths(&files, Path::new("/repo"), &["outside/b.rs".to_string()]);
    assert_eq!(result.paths, ["outside/b.rs"]);
    assert_eq!(result.skipped, 0);
}
