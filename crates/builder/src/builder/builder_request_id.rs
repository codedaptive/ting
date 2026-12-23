use super::BuilderRequest;

impl BuilderRequest {
    pub fn id(&self) -> u64 {
        match self {
            BuilderRequest::Ensure { id, .. }
            | BuilderRequest::SessionStart { id, .. }
            | BuilderRequest::SeedWorktree { id, .. }
            | BuilderRequest::CaughtUp { id, .. }
            | BuilderRequest::CheckFreshness { id, .. }
            | BuilderRequest::Sync { id, .. }
            | BuilderRequest::SyncPaths { id, .. }
            | BuilderRequest::CatchUpLayer { id, .. }
            | BuilderRequest::CatchUpStart { id, .. }
            | BuilderRequest::LayerState { id, .. }
            | BuilderRequest::Release { id, .. }
            | BuilderRequest::CleanUpQueue { id }
            | BuilderRequest::RunMaintenance { id }
            | BuilderRequest::QueueEmpty { id }
            | BuilderRequest::Register { id, .. }
            | BuilderRequest::QueuePlace { id, .. }
            | BuilderRequest::Init { id, .. }
            | BuilderRequest::Index { id, .. }
            | BuilderRequest::RemoveIndex { id, .. } => *id,
        }
    }
}
