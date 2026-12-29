use super::graph_need::GraphNeed;
use super::needed_graph::needed_graph;

#[test]
fn only_a_confirmed_over_ceiling_root_skips_its_graph_wait_without_a_lookup() {
    let ready = || Some(GraphNeed::Ready(Vec::new()));
    let looked_up = || Some(GraphNeed::Unread("looked up".into()));
    let rows = [
        (Some(9), false, ready(), 0),
        (Some(9), true, ready(), 0),
        (None, false, looked_up(), 1),
        (None, true, None, 0),
    ];
    for (over_ceiling, waiting, expected, lookups) in rows {
        let mut looked = 0;
        let need = needed_graph(over_ceiling, waiting, || {
            looked += 1;
            GraphNeed::Unread("looked up".into())
        });
        assert_eq!(
            (need, looked),
            (expected, lookups),
            "{over_ceiling:?} waiting={waiting}"
        );
    }
}
