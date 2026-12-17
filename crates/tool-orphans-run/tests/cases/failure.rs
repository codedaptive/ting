use super::run_orphans::checkout::checkout;
use vcs_steps::Step;
use std::path::Path;
use graph_data::GraphError;
use tool_orphans_fake::FakeStore;
use tool_orphans_run::{run_orphans, OrphansArgs};
use ccvcslib::Vcs;

#[test]
fn a_failed_currency_read_returns_the_original_error_before_search() {
    let vcs = checkout();
    let root = Path::new("/fixture");
    vcs.apply(root, Step::Write("broken.ts", "new")).unwrap();
    vcs.stage_all(root).unwrap();
    let args = OrphansArgs { base: Some("base".into()), format: None };
    let mut store = FakeStore::default();
    store.hashes.insert("broken.ts".into(), Err(GraphError::Unreadable("currency read failed".into())));
    let result = run_orphans(&vcs, &store, &graph_memory::MemoryGraph::default(), &graph_memory::MemoryGraph::default(), &source_memory::MemorySource::default(),
        &|_| panic!("unexpected search"), Path::new("/fixture"), &args, Default::default());
    assert_eq!(result.unwrap_err(), GraphError::Unreadable("currency read failed".into()));
}
