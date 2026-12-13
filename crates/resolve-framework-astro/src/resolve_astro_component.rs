//! Resolve an Astro component name to a component node (fork 4fdda779 src/resolution/frameworks/astro.ts:175-195).

use crate::in_referencing_folder::in_referencing_folder;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::NodeKind;

/// The id of the first component named `name` in `from_file`'s folder or below it; else of the only component by that
/// name. Several outside the folder resolve to none: picking the first would choose an arbitrary same-named component
/// in a multi-app monorepo (#764), so ambiguity falls through to the name-matcher's proximity scoring.
pub(crate) fn resolve_astro_component(
    name: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let mut components: Vec<_> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|node| node.kind == NodeKind::Component)
        .collect();
    if let Some(near) = in_referencing_folder(from_file, &components).into_iter().next() {
        return Some(near.id);
    }
    match components.len() {
        1 => components.pop().map(|node| node.id),
        _ => None,
    }
}
