//! `in_near_order`: a batched edge read regrouped by the asked order of its near ends, each group left as read.

use std::collections::HashMap;

use ::shared_model::Edge;

/// Stable-sort `edges` by the first position of each edge's near end in `near` (repeats allowed): the source when
/// `outgoing`, else the target. An edge whose near end is not in `near` goes last. Within one near end the input
/// order is kept exactly. The store orders a batch by endpoint id byte-wise, not by the order the ids were asked
/// in; this restores the asked order and keeps the store's order within each near end.
pub(super) fn in_near_order(edges: &mut [Edge], near: &[&str], outgoing: bool) {
    let mut rank: HashMap<&str, usize> = HashMap::with_capacity(near.len());
    for (position, id) in near.iter().enumerate() {
        rank.entry(id).or_insert(position);
    }
    edges.sort_by_key(|e| {
        let end = if outgoing { &e.source } else { &e.target };
        rank.get(end.as_str()).copied().unwrap_or(usize::MAX)
    });
}
