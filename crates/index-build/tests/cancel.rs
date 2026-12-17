#[path = "support/project.rs"]
mod support;
use index_build::index_repo;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use index_search::NoSearchSink;
use index_status::INDEX_STATE_KEY;
use index_types::IndexOptions;
use shared::test_support::TempDir;
use vcs_fake::Repository;
use ccvcslib::Vcs;
use std::sync::atomic::AtomicBool;
use graph_data::IndexCompletion;
use store_handle::Store;
use support::{project, write};

#[test]
fn with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared() {
    let git = Repository::default();
    let (root, store) = project("index-repo-git");
    git.make_repository(&root).unwrap();
    let head = git.commit_index(&root, "a", "a@b", "init").unwrap();
    let options = IndexOptions { git: Some(&git), ..support::options() };
    index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(head.0.as_str()));

    let dir = TempDir::new("index-repo-git-cancelled");
    let root = dir.join("project");
    write(&root, "src/lib.rs", "pub fn greet() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let root = dir.subdir("project");
    git.make_repository(&root).unwrap();
    git.commit_index(&root, "a", "a@b", "init").unwrap();
    let options = IndexOptions { threads: 1, window: 1, ..options };
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.begin_index_job(1).unwrap();
    let cancel = AtomicBool::new(true);
    let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&cancel)).unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some(""));
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), 0);
    assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some("failed"));
    assert_eq!((result.files_indexed, result.files_errored), (0, 1), "the set flag reaches the file's extraction");
    let record = store.file_by_path("src/lib.rs").unwrap().unwrap();
    let codes: Vec<Option<&str>> = record.errors.iter().flatten().map(|e| e.code.as_deref()).collect();
    assert_eq!(codes, [Some("kernel_cancelled")]);
    assert_eq!(record.node_count, 0);
}
