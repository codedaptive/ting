use crate::fake_file_reads_tests::FakeFileReads;
use super::run_orphans::checkout;
use vcs_fake::Repository;
use std::path::Path;
use store::StoreError;
use tool_orphans_model::test_support::FakeStore;
use tool_orphans_run::{run_orphans, OrphansArgs};
use ccvcslib::{ChangeKind, ChangedPath, Changes};

#[test]
fn a_failed_currency_read_returns_the_original_error_before_search() {
    let vcs = Repository {
        changes: Some(Ok(Some(Changes {
            paths: vec![ChangedPath { path: "broken.ts".into(), kind: ChangeKind::Added }],
            patch: Some(String::new()),
        }))), ..checkout()
    };
    let args = OrphansArgs { base: Some("main".into()), format: None };
    let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &FakeFileReads,
        &|_| panic!("unexpected search"), Path::new("/fixture"), &args, Default::default());
    assert!(matches!(result, Err(StoreError::Unreadable { path, reason })
        if path == Path::new("/fake/index") && reason == "currency read failed"));
}
