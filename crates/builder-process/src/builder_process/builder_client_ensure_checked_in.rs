use super::build_ask::BuildAsk;
use super::ensure_with::ensure_checked_with;
use super::BuilderClient;
use ::builder::EnsureOutcome;

impl BuilderClient {
    pub fn ensure_checked_in(
        &self,
        project_path: &str,
        anchor_root: Option<&str>,
        folder: Option<&str>,
    ) -> Result<EnsureOutcome, super::OverCeiling> {
        let ask = BuildAsk {
            project_path: project_path.to_string(),
            anchor_root: anchor_root.map(str::to_string),
            folder: folder.map(str::to_string),
        };
        ensure_checked_with(&self.shared, ask)
    }
}
