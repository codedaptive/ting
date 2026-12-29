// codechi:test rit
use super::*;
use ::shared::Language;
use ::tool_support::project::test_project::TestProject;
#[test]
fn read_explore_file_uses_the_project_file_source() {
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use ::tool_support::project::test_project::file_record;
    use std::sync::Arc;

    for (text, expected_text, expected_stale) in [
        ("indexed\r\n", "indexed\r\n", false),
        ("changed\r\n", "changed\r\n", true),
    ] {
        let mut record = file_record("a.ts", Language::Typescript, 1);
        record.content_hash = ::source_files::hash_content("indexed\r\n");
        let fixture = TestProject::with_rows("explore-read-memory", &[], &[], &[record], false);
        let files = FileSourceFixture {
            files: vec![("a.ts".into(), text.as_bytes().to_vec())],
            links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let source = MemoryFileSource::from_fixture(fixture.root(), &files, Some(1_000), false);
        let project = fixture.open().with_file_source(Arc::new(source));
        let snapshot = read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.ts").unwrap().unwrap();
        assert_eq!(snapshot.text, expected_text);
        assert_eq!(snapshot.stale, expected_stale);
    }
}

#[test]
fn rit_reading_source_preserves_cr_and_rejects_missing_or_outside_paths() {
    let fixture = TestProject::new("source-read", &[("deleted.ts", Language::Typescript, 1)], false);
    let project = fixture.open();
    std::fs::write(fixture.root().join("a.ts"), "  a\r\n\tb\r\n").unwrap();
    let snapshot = read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "a.ts").unwrap().unwrap();
    assert_eq!(snapshot.text, "  a\r\n\tb\r\n");
    assert!(!snapshot.fingerprint.is_empty());
    assert!(!snapshot.stale);
    assert!(read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "missing.ts").is_err());
    assert!(read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "../a.ts").is_err());
    let gone = read_explore_file(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), "deleted.ts").unwrap().unwrap();
    assert_eq!((gone.text.as_str(), gone.stale), ("", true));
}
