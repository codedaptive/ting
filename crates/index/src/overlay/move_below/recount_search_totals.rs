use shared::Node;
use store::{node_search_tokens, LayerSearchTotals, SearchTotals};

pub(super) fn recount_search_totals<'a>(
    held_after: impl Iterator<Item = &'a String>,
    own: &dyn Fn(&str) -> Vec<Node>,
    below: &dyn Fn(&str) -> Vec<Node>,
) -> LayerSearchTotals {
    let mut totals = LayerSearchTotals::default();
    for path in held_after {
        count(&mut totals.own, own(path));
        count(&mut totals.hidden, below(path));
    }
    totals
}

fn count(totals: &mut SearchTotals, nodes: Vec<Node>) {
    for node in nodes {
        totals.documents += 1;
        totals.tokens += u64::try_from(node_search_tokens(&node).len()).unwrap_or(u64::MAX);
    }
}
