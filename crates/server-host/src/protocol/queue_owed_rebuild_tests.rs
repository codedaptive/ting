// codechi:test zit
use super::queue_owed_rebuild::queue_owed_rebuild;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::shared::test_repo::TempDir;
use server_core::projects::{open_fake_project, OpenProjects};
use server_core::protocol::ToolRegistry;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct RecordingBuilder {
    calls: Mutex<Vec<(PathBuf, PathBuf, Option<String>)>>,
    outcome: ProjectEnsureOutcome,
}

impl ProjectBuilder for RecordingBuilder {
    fn ensure_in(&self, root: &Path, anchor: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        self.calls.lock().unwrap().push((root.to_path_buf(), anchor.to_path_buf(), folder.map(str::to_owned)));
        self.outcome.clone()
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn queue_owed_rebuild_queues_only_an_owed_root_and_returns_the_outcome_root() {
    for (case, owed, has_builder, outcome, returned, calls) in [
        ("ready", true, true, "ready", Some("returned"), 1),
        ("building", true, true, "building", Some("returned"), 1),
        ("not owed", false, true, "ready", None, 0),
        ("no builder", true, false, "ready", Some(""), 0),
        ("none", true, true, "none", Some(""), 1),
    ] {
        let tmp = TempDir::new("queue-owed");
        if owed {
            super::owed_rebuild_root_tests::rebuild_lock(&tmp.path, 2_147_483_647);
        }
        let root = tmp.path.join("returned");
        let outcome = match outcome {
            "ready" => ProjectEnsureOutcome::Ready { root },
            "building" => ProjectEnsureOutcome::Building { root },
            _ => ProjectEnsureOutcome::None { worktree: None, unbuilt: None },
        };
        let builder = Arc::new(RecordingBuilder { calls: Mutex::new(Vec::new()), outcome });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        let engine = if has_builder { engine.with_builder(builder.clone()) } else { engine };
        assert_eq!(queue_owed_rebuild(&engine, &tmp.path, true, Some(".named")), returned.map(|p| tmp.path.join(p)), "{case}");
        let expected = vec![(tmp.path.clone(), tmp.path.clone(), Some(".named".to_owned())); calls];
        assert_eq!(*builder.calls.lock().unwrap(), expected, "{case}");
    }
}
