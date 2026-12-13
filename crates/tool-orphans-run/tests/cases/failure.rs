use crate::{fake_file_reads_tests::FakeFileReads, fake_vcs_tests::FakeVcs};
use std::path::Path;
use store::{GraphError, StoreError};
use tool_orphans_model::test_support::FakeStore;
use tool_orphans_run::{run_orphans, OrphansArgs};
use vcs::{ChangeKind, ChangedPath, Changes};

#[test]
fn a_failed_currency_read_returns_the_original_error_before_search() {
    let vcs = FakeVcs {
        changes: Some(Changes {
            paths: vec![ChangedPath { path: "broken.ts".into(), kind: ChangeKind::Added }],
            patch: Some(String::new()),
        }),
        ..Default::default()
    };
    let args = OrphansArgs { base: Some("main".into()), format: None };
    let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &FakeFileReads,
        &|_| panic!("unexpected search"), Path::new("/fixture"), &args, Default::default());
    assert!(matches!(result, Err(StoreError::Graph(GraphError::Unreadable(message)))
        if message == (StoreError::Unreadable { path: "/fake/index".into(), reason: "currency read failed".into() }).to_string()));
}
