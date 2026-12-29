use super::cli_root::CliRoot;
use super::session_cli_command::BuilderReads;
use super::status_pick::StatusPick;
use super::status_root::{first_build_shown, name_lineage, unread};
use ::server_core::anchor::{levels_below_git_root, own_layer_published_in};
use ::server_core::protocol::CliCommandRequest;
use ::store::registry::RegistryState;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::Arc;

pub(super) fn late_pick(
    request: &CliCommandRequest,
    lineage: Option<Option<usize>>,
    reads: Option<BuilderReads>,
    layered: Option<usize>,
    start_built: Receiver<bool>,
    registry: Option<Arc<RegistryState>>,
) -> StatusPick {
    if let Some(Some(levels)) = lineage {
        let root = CliRoot::OverCeiling(request.start.clone(), levels);
        return StatusPick { root, reads: BuilderReads::default(), built: None, registry };
    }
    let mut reads = reads.unwrap_or_else(unread);
    let mut stat_bounded = false;
    let root = if first_build_shown(&reads) && start_built.try_recv() == Ok(false) {
        CliRoot::Building(request.start.clone())
    } else if request.start_is_root {
        CliRoot::Ready(request.start.clone())
    } else {
        let bound = layered.unwrap_or_else(|| levels_below_git_root(&request.start));
        stat_bounded = layered.is_none() && bound != usize::MAX;
        let Some(dir) = indexed_within(request, bound, registry.as_deref()) else {
            let mut reads = BuilderReads::default();
            if lineage.is_none() {
                name_lineage(&mut reads);
            }
            return StatusPick { root: CliRoot::Missing, reads, built: None, registry };
        };
        if dir != request.start {
            reads = unread();
        }
        CliRoot::Ready(dir)
    };
    if lineage.is_none() || stat_bounded {
        name_lineage(&mut reads);
    }
    StatusPick { root, reads, built: None, registry }
}

fn indexed_within(request: &CliCommandRequest, levels: usize, registry: Option<&RegistryState>) -> Option<PathBuf> {
    let folder = request.folder.as_deref();
    request
        .start
        .ancestors()
        .take(levels)
        .find(|dir| {
            ::store::location::database_path_in(dir, folder).is_file()
                || registry.is_some_and(|state| own_layer_published_in(state, dir, folder))
        })
        .map(Path::to_path_buf)
}
