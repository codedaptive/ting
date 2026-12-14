use crate::fake_file_reads_tests::FakeFileReads;
use super::run_orphans::checkout::checkout;
use vcs_steps::Step;
use std::path::Path;
use store::{GraphError, StoreError};
use tool_orphans_model::test_support::FakeStore;
use tool_orphans_run::{run_orphans, OrphansArgs};
use ccvcslib::Vcs;

#[test]
fn a_failed_currency_read_returns_the_original_error_before_search() {
    let vcs = checkout();
    let root = Path::new("/fixture");
    vcs.apply(root, Step::Write("broken.ts", "new")).unwrap();
    vcs.stage_all(root).unwrap();
    let args = OrphansArgs { base: Some("base".into()), format: None };
    let result = run_orphans(&vcs, &FakeStore::default(), &FakeFileReads, &FakeFileReads,
        &|_| panic!("unexpected search"), Path::new("/fixture"), &source_memory::MemorySource::default(), &args, Default::default());
    assert!(matches!(result, Err(StoreError::Graph(GraphError::Unreadable(message)))
        if message == (StoreError::Unreadable { path: "/fake/index".into(), reason: "currency read failed".into() }).to_string()));
}
