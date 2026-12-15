//! `CollectedImplementations`: one definition group's subtypes (fork 4fdda779 src/bin/codegraph.ts:2949-2966).

use super::implementation_row::ImplementationRow;
use ::shared_model::Node;

/// A definition group with its subtype rows and the hierarchy's direct count and bound.
pub(super) struct CollectedImplementations {
    pub group: Vec<Node>,
    pub rows: Vec<ImplementationRow>,
    pub direct_subtypes: usize,
    pub bounded: bool,
}
