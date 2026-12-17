//! `keep_shown`: collects the neighbours and call-site edges one group of a callers or callees answer prints.

use crate::NeighbourRows;
use ::shared_model::{Edge, Node};

/// Adds the neighbours one group prints, the first `take` inside the focus and the first `take` outside it, to
/// `shown.0`, and their call-site edges (`NeighbourRows::sites`, none for callees) to `shown.1`.
pub(crate) fn keep_shown(
    found: &NeighbourRows,
    inside: &[Node],
    outside: &[Node],
    take: usize,
    shown: &mut (Vec<Node>, Vec<Edge>),
) {
    for node in inside.iter().take(take).chain(outside.iter().take(take)) {
        shown.1.extend(found.sites.get(&node.id).into_iter().flatten().cloned());
        shown.0.push(node.clone());
    }
}
