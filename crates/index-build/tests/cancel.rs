#[path = "support/project.rs"]
mod support;
use index_build::index_repo;
use index_git::INDEXED_AT_COMMIT_KEY;
use index_search::NoSearchSink;
use index_status::INDEX_STATE_KEY;
use index_types::IndexOptions;
use repo_state::git::temp_dir;
use repo_state::{git::fake_vcs::FakeVcs, Revision};
use std::sync::atomic::AtomicBool;
use store::IndexCompletion;
use store::Store;
use support::{project, write};

#[test]
fn with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared() {
    let git = FakeVcs {
        revision: Box::new(|_| Ok(Revision("head1".into()))),
        dirty_paths: Box::new(|_| Ok(vec![])),
        ..FakeVcs::default()
    };
    let (root, store) = project("index-repo-git");
    let options = IndexOptions { git: Some(&git), ..support::options() };
    index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("head1"));

    let dir = temp_dir("index-repo-git-cancelled");
    let root = dir.join("project");
    write(&root, "src/lib.rs", "pub fn greet() {}\n");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let root = dir.subdir("project");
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
