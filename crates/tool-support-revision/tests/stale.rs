use graph_reader::contracts::rows::file;
use shared_model::Language;
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use source_memory::MemorySource;
use source_hash::hash_content;
use source_hash::indexed_hash_input;
use std::path::Path;
use tool_support_revision::is_stale;

#[test]
fn checks_current_bytes_even_at_the_same_size_and_time() {
    let path = Path::new("/memory/file.rs");
    let mut sources = MemorySource::default();
    let mut record = file("file.rs", Language::Rust);
    record.content_hash = hash_content("abc");
    assert!(is_stale(&sources, Some(&record), path));
    sources.insert(path, "abc", 0);
    assert!(is_stale(&sources, None, path));
    assert!(!is_stale(&sources, Some(&record), path));
    sources.insert(path, "xyz", 0);
    assert!(is_stale(&sources, Some(&record), path));
}

#[test]
fn oversize_hash_uses_the_stamp() {
    let path = Path::new("/memory/big.rs");
    let mut sources = MemorySource::default();
    let size = MAX_SOURCE_FILE_SIZE_BYTES + 1;
    sources.insert(path, vec![0; size as usize], 0);
    let mut record = file("big.rs", Language::Rust);
    record.content_hash = hash_content(&indexed_hash_input(size, || unreachable!()));
    assert!(!is_stale(&sources, Some(&record), path));
}

#[test]
fn dangling_link_is_unreadable_but_a_removed_parent_is_stale() {
    let mut sources = MemorySource::default();
    let path = Path::new("/tree/link.rs");
    let row = file("link.rs", Language::Rust);
    sources.symlink(path, "/tree/missing");
    assert!(!is_stale(&sources, Some(&row), path));
    sources.insert("/tree/parent", "", 1);
    assert!(is_stale(&sources, Some(&row), Path::new("/tree/parent/link.rs")));
}

use project_fake::{record, FakeProject};
use tool_protocol::ProjectHandle;

#[test]
fn content_and_presence() {
    let mut project = FakeProject::new("/fixture");
    let file = project.root.join("file.rs");
    let row = record("file.rs", Language::Rust, "�", 0);
    assert!(is_stale(project.sources(), Some(&row), &file));
    project.put("file.rs", [0xff]);
    assert!(is_stale(project.sources(), None, &file));
    assert!(!is_stale(project.sources(), Some(&row), &file));
    project.sources.overwrite(&file, [0], 2000).unwrap();
    assert!(is_stale(project.sources(), Some(&row), &file));
    project.sources.symlink(&file, "/missing");
    assert!(!is_stale(project.sources(), Some(&row), &file));
    assert!(!is_stale(project.sources(), Some(&row), &project.root));
}
