use super::build_ask::BuildAsk;
use super::ensure_with::ensure_with;
use super::BuilderClient;
use ::builder::EnsureOutcome;

impl BuilderClient {
    pub fn ensure_open_in(&self, project_path: &str, anchor_root: Option<&str>, folder: Option<&str>) -> EnsureOutcome {
        let ask = BuildAsk {
            project_path: project_path.to_string(),
            anchor_root: anchor_root.map(str::to_string),
            folder: folder.map(str::to_string),
            open: true,
        };
        ensure_with(&self.shared, ask)
    }
}
