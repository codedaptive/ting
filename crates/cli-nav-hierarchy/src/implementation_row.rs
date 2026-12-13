//! `ImplementationRow`: one listed subtype (fork 4fdda779 src/bin/codegraph.ts:2955-2964).

use ::graph::graph::type_hierarchy::HierarchyRelation;
use ::shared::Node;

/// A subtype within the requested depth, with its tie to the type above it and its tags.
pub(super) struct ImplementationRow {
    pub node: Node,
    pub relation: HierarchyRelation,
    pub depth: u32,
    /// The parent's name, only for subtypes deeper than one level.
    pub via: Option<String>,
    pub test: bool,
    pub synthesized: bool,
}
