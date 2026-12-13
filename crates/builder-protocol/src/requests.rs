use crate::builder_request::BuilderRequest;

impl BuilderRequest {
    /// The request one JSON line holds (surrounding whitespace, the newline included, is ignored). `Err` with
    /// serde's message for a line that is not JSON, has no known `op`, or lacks a field its op needs.
    pub fn from_line(line: &str) -> Result<BuilderRequest, String> {
        serde_json::from_str(line.trim()).map_err(|e| e.to_string())
    }
}

impl BuilderRequest {
    /// The request's `id`, which its one reply repeats.
    pub fn id(&self) -> u64 {
        match self {
            BuilderRequest::Ensure { id, .. }
            | BuilderRequest::SeedWorktree { id, .. }
            | BuilderRequest::CaughtUp { id, .. }
            | BuilderRequest::Sync { id, .. }
            | BuilderRequest::SyncPaths { id, .. }
            | BuilderRequest::CatchUpLayer { id, .. }
            | BuilderRequest::Release { id, .. }
            | BuilderRequest::CleanUpQueue { id }
            | BuilderRequest::RunMaintenance { id }
            | BuilderRequest::Register { id, .. }
            | BuilderRequest::Init { id, .. }
            | BuilderRequest::Index { id, .. }
            | BuilderRequest::RemoveIndex { id, .. } => *id,
        }
    }
}
