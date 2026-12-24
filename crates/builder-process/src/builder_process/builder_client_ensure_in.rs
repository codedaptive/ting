use super::BuilderClient;
use ::builder::EnsureOutcome;

impl BuilderClient {
    pub fn ensure_in(&self, project_path: &str, anchor_root: Option<&str>, folder: Option<&str>) -> EnsureOutcome {
        self.ensure_checked_in(project_path, anchor_root, folder)
            .unwrap_or(EnsureOutcome::NoIndex { worktree: None, unbuilt: None })
    }
}
