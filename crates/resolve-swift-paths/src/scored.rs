//! `Scored`: a declaration with how deep its scope is.

use shared_model::Node;

/// A candidate declaration of a type name, and the scope depth at which the site may name it.
#[derive(Debug, Clone)]
pub struct Scored {
    pub node: Node,
    pub depth: usize,
}
