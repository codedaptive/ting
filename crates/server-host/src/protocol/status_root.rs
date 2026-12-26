use super::built_memo::BuiltMemo;
use super::cli_root::CliRoot;
use super::queued_layer_state::queued_layer_state;
use super::session_cli_command::BuilderReads;
use super::status_builder_reads::status_builder_reads;
use crate::engine::Engine;
use ::server_core::deadline::{spawn_read, Deadline};
use ::server_core::projects::folder_key;
use ::server_core::protocol::{is_older_format, CliCommandRequest, LayerState};
use ::shared::git::canonical_path;
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Picked {
    root: CliRoot,
    own_layer: Option<bool>,
    updating: bool,
    may_be_queued: bool,
}

pub(super) fn status_root(
    engine: &Arc<Engine>,
    request: &CliCommandRequest,
    deadline: &Deadline,
) -> (CliRoot, BuilderReads) {
    let pending = {
        let (engine, start, folder) = (engine.clone(), request.start.clone(), request.folder.clone());
        let exact = request.start_is_root;
        spawn_read(move || pick(&engine, &start, exact, folder.as_deref()))
    };
    let Some(picked) = deadline.wait_for(&pending) else {
        return (CliRoot::Ready(request.start.clone()), (None, None, vec!["layerBuild", "indexSync"]));
    };
    let root = match &picked.root {
        CliRoot::Ready(root) | CliRoot::Building(root) => root,
        CliRoot::Missing if picked.may_be_queued => &request.start,
        CliRoot::OverCeiling(..) | CliRoot::Missing => return (picked.root, BuilderReads::default()),
    };
    let key = folder_key(root, request.folder.as_deref());
    let reads = status_builder_reads(engine.builder.clone(), root, key.as_deref(), deadline);
    if picked.may_be_queued {
        return queued_first_build(root, reads);
    }
    let updating = reads.0.is_none() && picked.updating;
    let root = root.clone();
    settle(picked, root, updating, reads)
}

fn pick(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>) -> Picked {
    let memo = BuiltMemo::default();
    let root = CliRoot::pick_without_builder(engine, start, exact, folder, &memo);
    let own_layer = match &root {
        CliRoot::Ready(root) | CliRoot::Building(root) if !engine.projects.is_fenced_in(root, folder) => {
            memo.own_layer_built(engine, root, folder)
        }
        _ => None,
    };
    let updating = match &root {
        CliRoot::Ready(root) | CliRoot::Building(root) if own_layer.is_some() => {
            engine.overlay_updating(root, folder_key(root, folder).as_deref())
        }
        _ => false,
    };
    let may_be_queued = matches!(root, CliRoot::Missing)
        && engine.state_dir.is_some()
        && engine.builder.is_some()
        && engine.vcs_root(start).is_none_or(|root| canonical_path(&root) == canonical_path(start));
    Picked { root, own_layer, updating, may_be_queued }
}

fn queued_first_build(start: &Path, reads: BuilderReads) -> (CliRoot, BuilderReads) {
    let layer_unfinished = matches!(reads.0, Some(LayerState::Queued | LayerState::Running));
    if layer_unfinished || queued_layer_state(reads.1.as_ref()).is_some() {
        return (CliRoot::Building(start.to_path_buf()), reads);
    }
    (CliRoot::Missing, BuilderReads::default())
}

fn settle(picked: Picked, root: PathBuf, updating: bool, reads: BuilderReads) -> (CliRoot, BuilderReads) {
    let (state, place, mut late) = reads;
    if updating {
        late.clear();
        return (CliRoot::Ready(root), (None, place, late));
    }
    match (picked.own_layer, &state) {
        (Some(true), None) => {
            late.retain(|part| *part != "layerBuild");
            return (picked.root, (Some(LayerState::Built), place, late));
        }
        (Some(false), None | Some(LayerState::Queued | LayerState::Running)) => {
            if place.is_some() {
                late.retain(|part| *part != "layerBuild");
            }
            return (CliRoot::Building(root), (state, place, late));
        }
        _ => {}
    }
    let shown = matches!(state, Some(LayerState::Queued | LayerState::Running | LayerState::Failed { .. }))
        || !late.is_empty()
        || is_older_format(state.as_ref(), place.as_ref());
    (if shown { CliRoot::Ready(root) } else { picked.root }, (state, place, late))
}
