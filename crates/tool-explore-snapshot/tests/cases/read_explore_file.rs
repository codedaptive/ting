use graph_data::StoreBatch;
use graph_reader::contracts::rows::file;
use project_fake::FakeProject;
use shared_model::Language;
use source_hash::hash_content;
use source_hash::oversize_stamp;
use tool_explore_snapshot::read_explore_file;

fn indexed(path: &str, hash: String) -> FakeProject {
    let mut record = file(path, Language::Typescript);
    record.content_hash = hash;
    FakeProject::with_rows("/snapshot", &StoreBatch { files: &[record], ..Default::default() }).unwrap()
}

#[test]
fn reading_source_preserves_cr_and_rejects_missing_or_outside_paths() {
    let mut project = indexed("deleted.ts", hash_content("deleted"));
    project.sources.insert(project.root.join("a.ts"), "  a\r\n\tb\r\n", 1000);
    let snapshot = read_explore_file(&project, "a.ts").unwrap();
    assert_eq!(snapshot.text, "  a\r\n\tb\r\n");
    assert!(!snapshot.fingerprint.is_empty());
    assert!(!snapshot.stale);
    assert!(read_explore_file(&project, "missing.ts").is_err());
    assert!(read_explore_file(&project, "../a.ts").is_err());
    let gone = read_explore_file(&project, "deleted.ts").unwrap();
    assert_eq!((gone.text.as_str(), gone.stale), ("", true));
}

#[test]
fn oversize_sources_retain_their_full_text() {
    let size = source_data::MAX_SOURCE_FILE_SIZE_BYTES + 1;
    let mut project = indexed("large.ts", hash_content(&oversize_stamp(size)));
    let text = "x".repeat(size as usize);
    let path = project.root.join("large.ts");
    project.sources.insert(&path, text.as_bytes(), 1);
    let snapshot = read_explore_file(&project, "large.ts").unwrap();
    assert_eq!(snapshot.text, text);
    assert!(!snapshot.stale);
    project.sources.insert(path, "y".repeat(size as usize + 1), 1);
    assert!(read_explore_file(&project, "large.ts").unwrap().stale);
}

#[test]
fn indexed_source_uses_the_bytes_returned_by_the_project() {
    let mut project = indexed("a.ts", hash_content("one"));
    let path = project.root.join("a.ts");
    project.sources.insert(&path, "one", 1);
    let original = read_explore_file(&project, "a.ts").unwrap();
    assert!(!original.stale);
    project.sources.insert(path, "two", 1);
    let edited = read_explore_file(&project, "a.ts").unwrap();
    assert_eq!(edited.text, "two");
    assert_ne!(edited.fingerprint, original.fingerprint);
    assert!(edited.stale);
}

#[test]
fn a_link_outside_the_root_cannot_supply_source() {
    let mut project = indexed("link.ts", hash_content("inside"));
    project.sources.insert("/other.ts", "outside", 1);
    project.sources.symlink(project.root.join("link.ts"), "/other.ts");
    let error = read_explore_file(&project, "link.ts").err().unwrap();
    assert!(error.contains("outside the project root"), "{error}");
}

#[test]
fn unreadable_indexed_paths_are_not_deletions() {
    let mut project = indexed("link.ts", hash_content("inside"));
    project.sources.symlink(project.root.join("link.ts"), project.root.join("missing.ts"));
    assert!(read_explore_file(&project, "link.ts").is_err());
    let escaped = indexed("../missing.ts", hash_content("outside"));
    assert!(read_explore_file(&escaped, "../missing.ts").is_err());
}

#[test]
fn a_directory_is_a_read_error() {
    let mut project = FakeProject::new("/snapshot");
    project.sources.insert(project.root.join("src/a.ts"), "", 1);
    let error = read_explore_file(&project, "src").err().unwrap();
    assert!(error.starts_with("reading source `src`"), "{error}");
}
