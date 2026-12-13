//! Identify generated edges during graph replacement and staging.

use shared_model::Edge;

/// A top-level non-null synthesis marker counts even when its value is false or zero.
pub fn is_synthesized(edge: &Edge) -> bool {
    edge.metadata
        .as_ref()
        .and_then(|metadata| metadata.get("synthesizedBy"))
        .is_some_and(|by| !by.is_null())
}
