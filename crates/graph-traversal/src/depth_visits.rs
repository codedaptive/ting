//! The shallowest-depth bookkeeping of the depth-limited walks (callers, callees, impact).

use std::collections::HashMap;

/// Depth-limited walks record the SHALLOWEST depth each node was expanded at. A node first reached through a
/// longer path at the depth limit is expanded again when a shorter path reaches it, so its own dependents within the
/// limit are not lost to edge order (fork #1974). Returns false when the node was already expanded at this depth or
/// nearer.
pub(super) fn enter_at_depth(
    visited: &mut HashMap<String, u32>,
    node_id: &str,
    depth: u32,
) -> bool {
    if !nearer_than_before(visited, node_id, depth) {
        return false;
    }
    visited.insert(node_id.to_string(), depth);
    true
}

/// Whether `depth` is nearer than any depth `node_id` was expanded at.
pub(super) fn nearer_than_before(
    visited: &HashMap<String, u32>,
    node_id: &str,
    depth: u32,
) -> bool {
    match visited.get(node_id) {
        Some(&seen) => depth < seen,
        None => true,
    }
}
