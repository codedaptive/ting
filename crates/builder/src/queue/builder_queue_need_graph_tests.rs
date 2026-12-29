// codechi:test zit
use super::queue_test_support::{graph_target, open_queue};
use super::JobKind;

#[test]
fn an_asked_layer_asks_the_graph_it_needs_until_the_need_is_dropped() {
    for (label, drop_before_ask, expected) in [
        ("needed", false, ["graph", "layer", "sibling"]),
        ("need dropped", true, ["layer", "sibling", "graph"]),
    ] {
        let (_dir, _clock, mut queue) = open_queue(&format!("need-graph-{drop_before_ask}"));
        let target = graph_target("/w", "main", "c1", None);
        let sibling = queue.enqueue(JobKind::Sync, "/sibling", None, &[]).unwrap();
        let graph = queue.enqueue_graph(&target, false, "/w").unwrap();
        let layer = queue.enqueue(JobKind::Open, "/layer", None, &[]).unwrap();
        queue.need_graph(&layer, target.key());
        if drop_before_ask {
            queue.drop_graph_need(&layer);
        }
        queue.ask("/layer", None);
        let names: Vec<&str> = queue
            .state()
            .waiting
            .iter()
            .map(|job| match job.id.as_str() {
                id if id == layer => "layer",
                id if id == graph => "graph",
                id if id == sibling => "sibling",
                _ => "other",
            })
            .collect();
        assert_eq!(names, expected, "{label}");
    }
}
