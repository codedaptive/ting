use super::needs_builder_ensure::needs_builder_ensure;
use crate::engine::Engine;
use ::builder::registry::{project_layer_of, ProjectKind};
use ::server_core::anchor::{resolve_repo_anchor, select_index_root_for_call};
use std::path::Path;

pub(crate) fn queue_open_build(engine: &Engine, launch_dir: &Path) {
    let (Some(builder), Some(state)) = (engine.builder.as_deref(), engine.state_dir.as_deref()) else {
        return;
    };
    let anchor = resolve_repo_anchor(launch_dir);
    let selected = select_index_root_for_call(launch_dir, true);
    let candidates = std::iter::once(anchor.root.as_path())
        .chain(selected.as_deref().filter(|root| *root != anchor.root));
    for root in candidates {
        let Some(layer) = project_layer_of(state, root) else {
            continue;
        };
        let needs = needs_builder_ensure(engine, builder, launch_dir, Some(root), None);
        match layer.kind {
            ProjectKind::Overlay => {
                engine.registered_overlay_open(root, &anchor.root, None, needs);
            }
            ProjectKind::Index if needs => engine.ensure_start(root, &anchor.root, None),
            ProjectKind::Index => {}
        }
        return;
    }
}
