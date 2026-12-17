//! `build_type_hierarchy`: the whole hierarchy of one type.

use ::shared_model::Node;
use graph_reader::GraphReader;

use super::can_have_hierarchy::can_have_hierarchy;
use super::dispatch_min_implementers::DISPATCH_MIN_IMPLEMENTERS;
use super::match_overrides::match_overrides;
use super::type_hierarchy::TypeHierarchy;
use super::walk_ancestors::walk_ancestors;
use super::walk_descendants::walk_descendants;

/// The supertypes and subtypes of `focus`, and, when `overrides`, which of its members redeclare an ancestor's.
/// No edge is invented: the tree is exactly the `extends`/`implements` edges the graph holds. Reads one batch of
/// edges per level each way plus two batched member reads, never one per node. `None` when the focus cannot
/// have a hierarchy or has no hierarchy edge either way, so a caller can gate on the result.
pub fn build_type_hierarchy(
    reader: &dyn GraphReader,
    focus: &Node,
    overrides: bool,
) -> Option<TypeHierarchy> {
    if !can_have_hierarchy(focus) {
        return None;
    }
    let ancestors = walk_ancestors(reader, focus);
    let down = walk_descendants(reader, focus);
    if ancestors.is_empty() && down.entries.is_empty() {
        return None;
    }
    let overrides = if overrides {
        match_overrides(reader, focus, &ancestors)
    } else {
        Vec::new()
    };
    Some(TypeHierarchy {
        focus: focus.clone(),
        ancestors,
        descendants: down.entries,
        direct_subtypes: down.direct_total,
        direct_implementers: down.direct_implementers,
        bounded: down.bounded,
        polymorphic: down.direct_implementers >= DISPATCH_MIN_IMPLEMENTERS,
        overrides,
    })
}
