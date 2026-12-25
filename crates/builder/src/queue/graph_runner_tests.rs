// codechi:test zut
use super::graph_runner::graph_runner;
use super::queue_test_support::graph_target;
use super::{Lane, Runner};

#[test]
fn a_graph_job_runs_on_its_graphs_layer_in_its_repository() {
    for (label, target) in [
        ("root", graph_target("/w", "main", "c1", None)),
        ("over a parent", graph_target("/x", "topic", "c2", Some("p"))),
    ] {
        let expected = Runner { repo: "/repo/.git".into(), lane: Lane::Overlay, root: target.key().layer(), folder: None };
        assert_eq!(graph_runner(&target), expected, "{label}");
    }
    assert_eq!(
        graph_runner(&graph_target("/w", "main", "c1", None)),
        graph_runner(&graph_target("/x", "topic", "c1", None)),
        "jobs on one graph share a runner"
    );
    assert_ne!(
        graph_runner(&graph_target("/w", "main", "c1", None)),
        graph_runner(&graph_target("/w", "main", "c2", None)),
        "different graphs of one repository run side by side"
    );
}
