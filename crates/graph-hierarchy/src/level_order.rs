//! The order of the entries within one hierarchy level.

use super::hierarchy_entry::HierarchyEntry;
use super::hierarchy_relation::HierarchyRelation;
use ::shared_text::locale_compare;

/// Sort one level: `extends` before `implements`, then by name, file path (both as `locale_compare`) and start
/// line. These keys stabilize the displayed tree; entries with equal keys retain their input order.
pub(super) fn sort_level(level: &mut [HierarchyEntry]) {
    let rank = |e: &HierarchyEntry| u8::from(e.relation == HierarchyRelation::Implements);
    level.sort_by(|a, b| {
        rank(a)
            .cmp(&rank(b))
            .then_with(|| locale_compare(&a.node.name, &b.node.name))
            .then_with(|| locale_compare(&a.node.file_path, &b.node.file_path))
            .then_with(|| a.node.start_line.cmp(&b.node.start_line))
    });
}
