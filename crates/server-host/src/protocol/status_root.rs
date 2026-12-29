use super::built_memo::BuiltMemo;
use super::cli_root::CliRoot;
use super::late_pick::late_pick;
use super::queued_layer_state::queued_layer_state;
use super::session_cli_command::BuilderReads;
use super::status_builder_reads::status_builder_reads;
use super::status_pick::StatusPick;
use crate::engine::Engine;
use ::server_core::anchor::levels_below_git_root;
use ::server_core::deadline::{spawn_read, Deadline};
use ::server_core::projects::folder_key;
use ::server_core::protocol::{is_older_format, CliCommandRequest, LayerState};
use ::shared::git::canonical_path;
use ::store::registry::RegistryState;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, OnceLock};

struct Picked {
    root: CliRoot,
    built: Option<bool>,
    own_layer: Option<bool>,
    layer_busy: bool,
    may_be_queued: bool,
    bound_unread: bool,
}

pub(super) fn status_root(
    engine: &Arc<Engine>,
    request: &CliCommandRequest,
    deadline: &Deadline,
) -> StatusPick {
    let registry = engine.projects.status_registry_state();
    let layered = Arc::new(OnceLock::new());
    let bound = {
        let (engine, start, layered) = (engine.clone(), request.start.clone(), layered.clone());
        spawn_read(move || *layered.get_or_init(|| engine.layered_levels(&start)))
    };
    let (report, start_built) = channel();
    let pending = {
        let (engine, start, folder) = (engine.clone(), request.start.clone(), request.folder.clone());
        let exact = request.start_is_root;
        spawn_read(move || pick(&engine, &start, exact, folder.as_deref(), &layered, report))
    };
    let (lineage_read, lineage) = channel();
    let start_reads = {
        let (engine, start, folder) = (engine.clone(), request.start.clone(), request.folder.clone());
        let deadline = deadline.clone();
        spawn_read(move || {
            let over = engine.lineage_over(&start);
            let _ = lineage_read.send(over);
            if over.is_some() {
                return BuilderReads::default();
            }
            let key = folder_key(&start, folder.as_deref());
            status_builder_reads(engine.builder.clone(), &start, key.as_deref(), &deadline)
        })
    };
    let picked = deadline.wait_for(&pending);
    let over = deadline.wait_for(&lineage);
    match (picked, over) {
        (None, _) => {
            let reads = deadline.wait_for(&start_reads);
            late_pick(request, over, reads, deadline.wait_for(&bound), start_built, registry)
        }
        (Some(_), Some(Some(levels))) => over_ceiling(request, levels, registry),
        (Some(picked), _) => {
            let (built, bound_unread) = (picked.built, picked.bound_unread);
            let (root, mut reads) = settled_pick(engine, request, picked, &start_reads, deadline);
            let lineage_unread = match root {
                CliRoot::Ready(_) | CliRoot::Building(_) => over.is_none() || bound_unread,
                CliRoot::Missing => over.is_none(),
                CliRoot::OverCeiling(..) => false,
            };
            if lineage_unread {
                name_lineage(&mut reads);
            }
            StatusPick { root, reads, built, registry }
        }
    }
}

fn over_ceiling(request: &CliCommandRequest, levels: usize, registry: Option<Arc<RegistryState>>) -> StatusPick {
    let root = CliRoot::OverCeiling(request.start.clone(), levels);
    StatusPick { root, reads: BuilderReads::default(), built: None, registry }
}

fn settled_pick(
    engine: &Engine,
    request: &CliCommandRequest,
    picked: Picked,
    start_reads: &Receiver<BuilderReads>,
    deadline: &Deadline,
) -> (CliRoot, BuilderReads) {
    let root = match &picked.root {
        CliRoot::Ready(root) | CliRoot::Building(root) => root,
        CliRoot::Missing if picked.may_be_queued => &request.start,
        CliRoot::OverCeiling(..) | CliRoot::Missing => return (picked.root, BuilderReads::default()),
    };
    let reads = if *root == request.start {
        deadline.wait_for(start_reads).unwrap_or_else(unread)
    } else {
        let key = folder_key(root, request.folder.as_deref());
        status_builder_reads(engine.builder.clone(), root, key.as_deref(), deadline)
    };
    if picked.may_be_queued {
        queued_first_build(root, reads)
    } else {
        let root = root.clone();
        settle(picked, root, reads)
    }
}

fn pick(
    engine: &Engine,
    start: &Path,
    exact: bool,
    folder: Option<&str>,
    layered: &OnceLock<usize>,
    report: Sender<bool>,
) -> Picked {
    let memo = BuiltMemo { start: RefCell::new(Some((canonical_path(start), report))), ..Default::default() };
    let known = if exact { Some(1) } else { layered.get().copied() };
    let levels = known.unwrap_or_else(|| levels_below_git_root(start));
    let bound_unread = known.is_none() && levels != usize::MAX;
    let root = CliRoot::pick_without_builder(engine, start, exact, folder, levels, &memo);
    let (built, own_layer, layer_busy) = match &root {
        CliRoot::Ready(root) | CliRoot::Building(root) if !engine.projects.is_fenced_in(root, folder) => (
            Some(memo.built(engine, root, folder)),
            memo.own_layer_built(engine, root, folder),
            memo.layer_busy.get(),
        ),
        _ => (None, None, false),
    };
    let may_be_queued = matches!(root, CliRoot::Missing)
        && engine.state_dir.is_some()
        && engine.builder.is_some()
        && engine.vcs_root(start).is_none_or(|root| canonical_path(&root) == canonical_path(start));
    Picked { root, built, own_layer, layer_busy, may_be_queued, bound_unread }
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

pub(super) fn name_lineage(reads: &mut BuilderReads) {
    if !reads.2.contains(&"lineage") {
        reads.2.push("lineage");
    }
}

fn settle(picked: Picked, root: PathBuf, reads: BuilderReads) -> (CliRoot, BuilderReads) {
    let (state, place, mut late) = reads;
    match (picked.own_layer, &state) {
        (_, None) if picked.layer_busy => {
            if !late.contains(&"layerBuild") {
                late.push("layerBuild");
            }
        }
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
