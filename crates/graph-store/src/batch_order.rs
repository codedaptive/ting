//! `in_id_order`: the order `InMemoryGraph` gives a batched edge read, applied to the store's batch order.

use std::collections::HashMap;

use ::shared_model::Edge;

/// Sort `edges`, read for the ids `asked` (repeats allowed), as `InMemoryGraph` lists them: grouped by the first
/// position of their near end in `asked`, each group in the single-id read's order: kind text, far end, line, column
/// (a missing line or column first, as SQLite sorts NULL). The near end is the source when `outgoing`, else the
/// target. The store orders a batch by endpoint id byte-wise, then kind, then `edges.id`: neither the asked order
/// nor the single-id read's order, so this regroups by asked position and re-sorts each group to match
/// `InMemoryGraph`, at the cost of one sort of rows already read.
pub(super) fn in_id_order(edges: &mut [Edge], asked: &[&str], outgoing: bool) {
    let mut rank: HashMap<&str, usize> = HashMap::with_capacity(asked.len());
    for (position, id) in asked.iter().enumerate() {
        rank.entry(id).or_insert(position);
    }
    let ends = |e: &Edge| -> (usize, String, String) {
        let (near, far) = if outgoing {
            (&e.source, &e.target)
        } else {
            (&e.target, &e.source)
        };
        let position = rank.get(near.as_str()).copied().unwrap_or(usize::MAX);
        (position, e.kind.as_str().to_string(), far.clone())
    };
    edges.sort_by_cached_key(|e| {
        let (position, kind, far) = ends(e);
        (position, kind, far, e.line, e.column)
    });
}
