use super::cli_root::CliRoot;
use super::session_cli_command::BuilderReads;
use super::status_pick::StatusPick;
use super::status_root::{first_build_shown, unread};
use ::server_core::anchor::{levels_below_root, own_layer_published_in};
use ::server_core::protocol::CliCommandRequest;
use ::store::registry::RegistryState;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::Arc;

pub(super) fn late_pick(
    request: &CliCommandRequest,
    (levels, reads): (Option<usize>, BuilderReads),
    layered: Option<usize>,
    start_built: Receiver<bool>,
    registry: Option<Arc<RegistryState>>,
) -> StatusPick {
    if let Some(levels) = levels {
        return StatusPick { root: CliRoot::OverCeiling(request.start.clone(), levels), reads, built: None, registry };
    }
    if first_build_shown(&reads) && start_built.try_recv() == Ok(false) {
        return StatusPick { root: CliRoot::Building(request.start.clone()), reads, built: None, registry };
    }
    if request.start_is_root {
        return StatusPick { root: CliRoot::Ready(request.start.clone()), reads, built: None, registry };
    }
    let bound = layered.unwrap_or_else(|| {
        ::shared::git::git_root_by_stat(&request.start)
            .map_or(usize::MAX, |root| levels_below_root(&request.start, &root))
    });
    let folder = request.folder.as_deref();
    let root = request
        .start
        .ancestors()
        .take(bound)
        .find(|dir| {
            ::store::location::database_path_in(dir, folder).is_file()
                || registry.as_deref().is_some_and(|state| own_layer_published_in(state, dir, folder))
        })
        .map(Path::to_path_buf)
        .unwrap_or_else(|| request.start.clone());
    let mut reads = if root == request.start { reads } else { unread() };
    if layered.is_none() && !reads.2.contains(&"lineage") {
        reads.2.push("lineage");
    }
    StatusPick { root: CliRoot::Ready(root), reads, built: None, registry }
}
