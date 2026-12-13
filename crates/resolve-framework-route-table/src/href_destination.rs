//! A route an href names, with the arm that named it (fork frameworks/nextjs.ts:174-179).

use resolve_framework_href::HrefLiteral;
use ::shared_model::Node;

/// The route node, and the arm of the href expression it came from; the arm's `display` is the edge's `href`.
#[derive(Debug, Clone)]
pub struct HrefDestination {
    pub node: Node,
    pub href: HrefLiteral,
}
