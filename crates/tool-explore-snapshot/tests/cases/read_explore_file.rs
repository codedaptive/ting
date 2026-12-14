use shared_model::Language;
use tool_explore_snapshot::*;
use graph_reader::contracts::rows::file;
use shared::test_support::TempDir;
#[test]
fn reading_source_preserves_cr_and_rejects_missing_or_outside_paths() {
    let dir = TempDir::new("snapshot");
    let mut project = project_fake::FakeProject::with_rows(&dir.path, &graph_api::StoreBatch {
        files: &[file("deleted.ts", Language::Typescript)], ..Default::default()
    }).unwrap();
    std::fs::write(dir.join("a.ts"), "different bytes").unwrap();
    project.sources.insert(dir.join("a.ts"), "  a\r\n\tb\r\n", 1000);
    let snapshot = read_explore_file(&project, "a.ts").unwrap();
    assert_eq!(snapshot.text, "  a\r\n\tb\r\n");
    assert!(!snapshot.fingerprint.is_empty());
    assert!(!snapshot.stale);
    assert!(read_explore_file(&project, "missing.ts").is_err());
    assert!(read_explore_file(&project, "../a.ts").is_err());
    // An indexed file gone from disk (rule 55): no source, listed stale.
    let gone = read_explore_file(&project, "deleted.ts").unwrap();
    assert_eq!((gone.text.as_str(), gone.stale), ("", true));
}

#[test]
fn oversize_sources_retain_their_full_text() {
    let dir = TempDir::new("oversize");
    let path = dir.join("large.ts");
    let text = "x".repeat(source_data::MAX_SOURCE_FILE_SIZE_BYTES as usize + 1);
    std::fs::write(&path, &text).unwrap();
    let mut project = project_fake::FakeProject::new(&dir.path);
    project.sources.insert(path, text.as_bytes(), 1);
    assert_eq!(read_explore_file(&project, "large.ts").unwrap().text, text);
}

#[cfg(unix)]
#[test]
fn a_link_outside_the_root_cannot_supply_source() {
    let dir = TempDir::new("escape");
    let root = dir.join("root");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(dir.join("other.ts"), "outside").unwrap();
    std::os::unix::fs::symlink(dir.join("other.ts"), root.join("link.ts")).unwrap();
    let mut project = project_fake::FakeProject::new(&root);
    project.sources.insert(dir.join("other.ts"), "outside", 1);
    project.sources.symlink(root.join("link.ts"), dir.join("other.ts"));
    let error = read_explore_file(&project, "link.ts").err().unwrap();
    assert!(error.contains("outside the project root"), "{error}");
}
