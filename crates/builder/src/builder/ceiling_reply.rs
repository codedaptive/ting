use std::path::Path;

use super::{BuilderReply, BuilderRequest, OverCeiling};
use ::shared::git::canonical_path;

pub(super) fn ceiling_reply(
    request: &BuilderRequest,
    over: impl Fn(&Path) -> Option<OverCeiling>,
) -> Option<BuilderReply> {
    use BuilderRequest::*;
    let refusal = match request {
        Ensure { project_path, .. }
        | SessionStart { project_path, .. }
        | SeedWorktree { project_path, .. } => over(&canonical_path(Path::new(project_path))),
        CheckFreshness { root, .. }
        | Sync { root, .. }
        | SyncPaths { root, .. }
        | CatchUpLayer { root, .. }
        | CatchUpStart { root, .. }
        | Init { root, .. }
        | Index { root, .. } => over(Path::new(root)),
        CaughtUp { .. }
        | LayerState { .. }
        | Release { .. }
        | CleanUpQueue { .. }
        | RunMaintenance { .. }
        | QueueEmpty { .. }
        | Register { .. }
        | QueuePlace { .. }
        | RemoveIndex { .. } => return None,
    }?;
    Some(BuilderReply {
        id: request.id(),
        ok: false,
        result: serde_json::to_value(&refusal).ok(),
        error: Some(refusal.message()),
        error_name: Some("LineageCeilingError".into()),
    })
}
