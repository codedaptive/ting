use super::cli_root::CliRoot;
use super::session_cli_command::BuilderReads;
use super::status_pick::StatusPick;
use super::status_root::{first_build_shown, unread};
use ::server_core::anchor::nearest_built_root;
use ::server_core::protocol::CliCommandRequest;
use std::sync::mpsc::Receiver;

pub(super) fn late_pick(
    request: &CliCommandRequest,
    (levels, reads): (Option<usize>, BuilderReads),
    start_built: Receiver<bool>,
) -> StatusPick {
    if let Some(levels) = levels {
        return StatusPick { root: CliRoot::OverCeiling(request.start.clone(), levels), reads, built: None };
    }
    if first_build_shown(&reads) && start_built.try_recv() == Ok(false) {
        return StatusPick { root: CliRoot::Building(request.start.clone()), reads, built: None };
    }
    let root = if request.start_is_root {
        request.start.clone()
    } else {
        nearest_built_root(&request.start, &|dir| {
            ::store::location::database_path_in(dir, request.folder.as_deref()).is_file()
        })
        .unwrap_or_else(|| request.start.clone())
    };
    let reads = if root == request.start { reads } else { unread() };
    StatusPick { root: CliRoot::Ready(root), reads, built: None }
}
