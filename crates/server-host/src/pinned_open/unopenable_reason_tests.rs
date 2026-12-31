// codechi:test rit
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use ::store::location::DEFAULT_INDEX_DIR;
use super::{PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_existing_file_is_skipped_as_not_a_directory() {
    let dir = TempDir::new("pinned-file");
    let root = dir.join("file");
    std::fs::write(&root, "").unwrap();
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} skipped: not a directory", root.display()
    )]);
}

#[test]
fn zut_missing_directory_is_skipped() {
    let dir = TempDir::new("pinned-gone");
    let root = dir.join("gone");
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} skipped: directory is gone", root.display()
    )]);
}

#[test]
fn zut_directory_without_database_is_skipped() {
    let dir = TempDir::new("pinned-no-index");
    let root = dir.join("root");
    std::fs::create_dir_all(root.join(DEFAULT_INDEX_DIR)).unwrap();
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert!(deps.opens.lock().unwrap().is_empty());
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} skipped: no index", root.display()
    )]);
}

#[test]
fn zut_database_file_allows_open() {
    let dir = TempDir::new("pinned-indexed");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.opens.lock().unwrap(), vec![root]);
    assert!(deps.logs.lock().unwrap().is_empty());
}
