//! A parameterized route (fork frameworks/expo-router.ts:599-602).

use ::shared_model::Node;

/// A route whose path takes parameters, with that path split into segments after the leading `/`.
#[derive(Debug, Clone)]
pub struct RouteEntry {
    pub node: Node,
    pub segs: Vec<String>,
}
