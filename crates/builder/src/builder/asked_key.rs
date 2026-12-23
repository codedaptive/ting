use super::hold_key::HoldKey;
use super::BuilderRequest;

pub(super) fn asked_key(
    request: &BuilderRequest,
    key_of: impl Fn(&str, Option<&str>) -> HoldKey,
    key_near: impl Fn(&str, Option<&str>) -> HoldKey,
) -> Option<HoldKey> {
    match request {
        BuilderRequest::Ensure { project_path, folder, .. } => Some(key_near(project_path, folder.as_deref())),
        BuilderRequest::Sync { root, folder, .. }
        | BuilderRequest::CheckFreshness { root, folder, .. }
        | BuilderRequest::SyncPaths { root, folder, .. }
        | BuilderRequest::CatchUpLayer { root, folder, .. }
        | BuilderRequest::Init { root, folder, .. }
        | BuilderRequest::Index { root, folder, .. } => Some(key_of(root, folder.as_deref())),
        BuilderRequest::QueuePlace { root, folder, ask: true, .. }
        | BuilderRequest::LayerState { root, folder, ask: true, .. } => Some(key_of(root, folder.as_deref())),
        BuilderRequest::SessionStart { .. }
        | BuilderRequest::SeedWorktree { .. }
        | BuilderRequest::CaughtUp { .. }
        | BuilderRequest::CatchUpStart { .. }
        | BuilderRequest::LayerState { ask: false, .. }
        | BuilderRequest::Release { .. }
        | BuilderRequest::CleanUpQueue { .. }
        | BuilderRequest::RunMaintenance { .. }
        | BuilderRequest::QueueEmpty { .. }
        | BuilderRequest::Register { .. }
        | BuilderRequest::QueuePlace { ask: false, .. }
        | BuilderRequest::RemoveIndex { .. } => None,
    }
}
