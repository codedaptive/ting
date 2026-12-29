use super::built_memo::BuiltMemo;
use super::cli_root::CliRoot;
use super::late_pick::late_pick;
use super::queued_layer_state::queued_layer_state;
use super::session_cli_command::BuilderReads;
use super::status_builder_reads::status_builder_reads;
use super::status_pick::StatusPick;
use crate::engine::Engine;
use ::server_core::deadline::{spawn_read, Deadline};
use ::server_core::projects::folder_key;
use ::server_core::protocol::{is_older_format, CliCommandRequest, LayerState};
use ::shared::git::canonical_path;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;

struct Picked {
    root: CliRoot,
    built: Option<bool>,
    own_layer: Option<bool>,
    may_be_queued: bool,
}

pub(super) fn status_root(
    engine: &Arc<Engine>,
    request: &CliCommandRequest,
    deadline: &Deadline,
) -> StatusPick {
    let registry = engine.projects.status_registry_state();
    let (report, start_built) = channel();
    let pending = {
        let (engine, start, folder) = (engine.clone(), request.start.clone(), request.folder.clone());
        let exact = request.start_is_root;
        spawn_read(move || pick(&engine, &start, exact, folder.as_deref(), report))
    };
    let bound = {
        let (engine, start) = (engine.clone(), request.start.clone());
        spawn_read(move || engine.layered_levels(&start))
    };
    let start_reads = {
        let (engine, start, folder) = (engine.clone(), request.start.clone(), request.folder.clone());
        let deadline = deadline.clone();
        spawn_read(move || {
            if let Some(levels) = engine.lineage_over(&start) {
                return (Some(levels), BuilderReads::default());
            }
            let key = folder_key(&start, folder.as_deref());
            (None, status_builder_reads(engine.builder.clone(), &start, key.as_deref(), &deadline))
        })
    };
    let receive = || start_reads.recv().unwrap_or_else(|_| (None, unread()));
    let Some(picked) = deadline.wait_for(&pending) else {
        return late_pick(request, receive(), deadline.wait_for(&bound), start_built, registry);
    };
    let root = match &picked.root {
        CliRoot::Ready(root) | CliRoot::Building(root) => root,
        CliRoot::Missing if picked.may_be_queued => &request.start,
        CliRoot::OverCeiling(..) | CliRoot::Missing => {
            return StatusPick { root: picked.root, reads: BuilderReads::default(), built: None, registry };
        }
    };
    let reads = if *root == request.start {
        receive().1
    } else {
        let key = folder_key(root, request.folder.as_deref());
        status_builder_reads(engine.builder.clone(), root, key.as_deref(), deadline)
    };
    let built = picked.built;
    let (root, reads) = if picked.may_be_queued {
        queued_first_build(root, reads)
    } else {
        let root = root.clone();
        settle(picked, root, reads)
    };
    StatusPick { root, reads, built, registry }
}

fn pick(engine: &Engine, start: &Path, exact: bool, folder: Option<&str>, report: Sender<bool>) -> Picked {
    let memo = BuiltMemo { start: RefCell::new(Some((canonical_path(start), report))), ..Default::default() };
    let root = CliRoot::pick_without_builder(engine, start, exact, folder, &memo);
    let (built, own_layer) = match &root {
        CliRoot::Ready(root) | CliRoot::Building(root) if !engine.projects.is_fenced_in(root, folder) => {
            (Some(memo.built(engine, root, folder)), memo.own_layer_built(engine, root, folder))
        }
        _ => (None, None),
    };
    let may_be_queued = matches!(root, CliRoot::Missing)
        && engine.state_dir.is_some()
        && engine.builder.is_some()
        && engine.vcs_root(start).is_none_or(|root| canonical_path(&root) == canonical_path(start));
    Picked { root, built, own_layer, may_be_queued }
}

fn queued_first_build(start: &Path, reads: BuilderReads) -> (CliRoot, BuilderReads) {
    if first_build_shown(&reads) {
        return (CliRoot::Building(start.to_path_buf()), reads);
    }
    (CliRoot::Missing, BuilderReads::default())
}

pub(super) fn first_build_shown((layer, place, _): &BuilderReads) -> bool {
    matches!(layer, Some(LayerState::Queued | LayerState::Running)) || queued_layer_state(place.as_ref()).is_some()
}

pub(super) fn unread() -> BuilderReads {
    (None, None, vec!["layerBuild", "indexSync"])
}

fn settle(picked: Picked, root: PathBuf, reads: BuilderReads) -> (CliRoot, BuilderReads) {
    let (state, place, mut late) = reads;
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
