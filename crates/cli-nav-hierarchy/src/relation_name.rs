//! `relation_name`: a subtype's relation as the fork spells it (fork 4fdda779 src/bin/codegraph.ts:2959,2993).

use ::graph::graph::type_hierarchy::HierarchyRelation;

/// `implements` or `extends`, the edge kind's name, in both the JSON and the text answer.
pub(super) fn relation_name(relation: HierarchyRelation) -> &'static str {
    match relation {
        HierarchyRelation::Implements => "implements",
        HierarchyRelation::Extends => "extends",
    }
}
