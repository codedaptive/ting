use super::graph_need::GraphNeed;

pub(super) fn needed_graph(
    over_ceiling: Option<usize>,
    waiting: bool,
    lookup: impl FnOnce() -> GraphNeed,
) -> Option<GraphNeed> {
    if over_ceiling.is_some() {
        return Some(GraphNeed::Ready(Vec::new()));
    }
    (!waiting).then(lookup)
}
