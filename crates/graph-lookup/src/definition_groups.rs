//! `DefinitionGroups`: definitions grouped by file and qualified name.

use ::shared_model::Node;

/// What `group_definitions` returns.
#[derive(Debug, Clone, PartialEq)]
pub struct DefinitionGroups {
    /// One group per (file path, qualified name), in the order first met; same-file overloads stay together.
    pub groups: Vec<Vec<Node>>,
    /// A file hint matched nothing, so every definition was kept; the caller must disclose it.
    pub filtered_out: bool,
}
