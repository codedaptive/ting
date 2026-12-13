//! `UniquePaths`: paths in first-seen order, each once.

use std::collections::HashSet;

/// An insertion-ordered set of paths (`insert` adds one), the role a JavaScript `Set` plays in the fork's discovery.
#[derive(Debug, Default)]
pub struct UniquePaths {
    pub seen: HashSet<String>,
    pub order: Vec<String>,
}
