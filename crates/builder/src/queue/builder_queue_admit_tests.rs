use std::path::Path;

use super::builder_queue_admit::builder_queue_admit;
use super::queue_test_support::{graph_job, graph_target, job};
use super::JobKind;

#[test]
fn a_graph_without_a_folder_is_refused_without_probing_the_common_directory() {
    for (kind, folder) in [(JobKind::PrepareGraph, None), (JobKind::BuildRootGraph, Some(String::new()))] {
        let mut graph = graph_job("g", kind, graph_target("/common", "main", "one", None));
        graph.folder = folder;
        assert!(builder_queue_admit(&graph, &|_| unreachable!()).is_err(), "{kind:?}");
    }
}

#[test]
fn index_maintenance_checks_the_root_even_with_a_separate_folder() {
    let mut checkpoint = job("wal", JobKind::MaintainTruncateWal, "/index");
    checkpoint.folder = Some("/other".into());
    let error = builder_queue_admit(&checkpoint, &|path| (path == Path::new("/index")).then_some(11))
        .unwrap_err()
        .to_string();
    assert!(error.contains("/index") && error.contains("11"), "{error}");
}
