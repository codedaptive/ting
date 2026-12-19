//! The recording test builder's `ProjectBuilder` implementation.

use super::test_builder::RecordingBuilder;
use super::{ProjectBuilder, ProjectEnsureOutcome};
use ::builder::BuilderFreshness;
use std::path::Path;

impl ProjectBuilder for RecordingBuilder {
    fn queue_place_in(&self, root: &Path, key: Option<&str>, ask: bool) -> Option<::server_core::protocol::QueuePlace> {
        self.queue_reads.lock().unwrap().push((root.to_owned(), key.map(str::to_owned), ask));
        None
    }

    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        record(
            self,
            format!("ensure {} {}", project_path.display(), anchor_root.display()),
        );
        self.outcome.lock().unwrap().clone()
    }

    /// The server's own folder is `ensure`; a named folder is recorded with its key and answered with the trait's
    /// named-folder default, so the configured outcome stays the server's own folder's.
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let Some(folder) = folder else {
            return self.ensure(project_path, anchor_root);
        };
        record(self, format!("ensure {} {} in {folder}", project_path.display(), anchor_root.display()));
        ProjectEnsureOutcome::default()
    }

    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.fresh
            .lock()
            .unwrap()
            .as_ref()
            .filter(|fresh| Path::new(&fresh.root) == root)
            .cloned()
    }

    fn release(&self, root: &Path) {
        record(self, format!("release {}", root.display()));
    }

    fn stop(&self) {
        record(self, "stop".to_string());
    }
}

fn record(builder: &RecordingBuilder, line: String) {
    builder.asked.lock().unwrap().push(line);
}
