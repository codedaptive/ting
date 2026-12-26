// codechi:test rit
use super::CallReadiness;
use super::index_gate_note_in::index_gate_note_in;
use super::session_builder_support_tests::{building_text, marker, Harness};
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{QueuePlace, ToolRegistry, ToolResult};
use ::shared::test_repo::{init_repo, TempDir};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Records each `ensure_in` as `(project_path, anchor_root, folder)`.
#[derive(Default)]
struct FolderEnsures(Mutex<Vec<(String, String, Option<String>)>>);

impl ProjectBuilder for FolderEnsures {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("the gate asks ensure_in")
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let paths = (project_path.display().to_string(), anchor_root.display().to_string());
        self.0.lock().unwrap().push((paths.0, paths.1, folder.map(str::to_string)));
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_cli_index_root_in_a_named_folder_is_ensured_in_that_folder() {
        let tmp = TempDir::new("seed-gate-in-folder");
        let root = tmp.join("plain");
        std::fs::create_dir_all(&root).unwrap();
        marker(&root);
        let builder = Arc::new(FolderEnsures::default());
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let anchor = resolve_repo_anchor(&root);
        assert_eq!(index_gate_note_in(&engine, &root, &anchor, Some(&root), Some(".custom"), &mut CallReadiness::Ready, true), None);
        let root = root.display().to_string();
        assert_eq!(*builder.0.lock().unwrap(), [(root.clone(), anchor.root.display().to_string(), Some(".custom".to_string()))]);
    }

    #[test]
    fn zit_building_answers_the_building_note_when_no_index_is_at_the_building_root() {
        let rows = [("an index only at an ancestor", true), ("no index", false)];
        for (case, at_parent) in rows {
            let tmp = TempDir::new("seed-gate-building-index");
            let building = tmp.join("child");
            std::fs::create_dir_all(&building).unwrap();
            if at_parent {
                marker(&tmp.path);
            }
            let h = Harness::new(&tmp.path, None);
            h.outcome(ProjectEnsureOutcome::Building { root: building.clone() });
            let anchor = resolve_repo_anchor(&tmp.path);
            for (ask, expected) in [(false, vec![]), (true, vec![(building.clone(), None, true)])] {
                let note = index_gate_note_in(&h.engine, &building, &anchor, None, None, &mut CallReadiness::Ready, ask);
                assert_eq!(note, Some(ToolResult::text(building_text(&building))), "{case}, ask={ask}");
                assert_eq!(*h.builder.queue_reads.lock().unwrap(), expected, "{case}, ask={ask}");
            }
            let notes = h.engine.builder_guidance.lock().unwrap();
            assert!(notes.unbuilt_directories.is_empty(), "{case}");
        }
    }
}

struct Unindexed {
    place: QueuePlace,
    reads: Mutex<Vec<(PathBuf, bool)>>,
}

impl ProjectBuilder for Unindexed {
    fn queue_place_in(&self, root: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.reads.lock().unwrap().push((root.into(), ask));
        Some(self.place.clone())
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::None { unbuilt: None }
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn zit_a_worktree_with_no_index_answers_the_building_note_with_its_queue_place() {
    let queued = QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 };
    for (case, place, ask, tail) in [
        ("queued", queued.clone(), true, " Its build is queued: 2 jobs wait ahead of it."),
        ("running", QueuePlace::Running, true, ""),
        ("a tool that asks for no job", queued, false, ""),
    ] {
        let tmp = TempDir::new("index-gate-worktree");
        let worktree = init_repo(&tmp.join("worktree"));
        let path = worktree.join("src");
        let builder = Arc::new(Unindexed { place, reads: Mutex::default() });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let mut readiness = CallReadiness::Ready;
        let note = index_gate_note_in(&engine, &path, &resolve_repo_anchor(&tmp.path), None, None, &mut readiness, ask);
        assert_eq!(note, Some(ToolResult::text(format!("{}{tail}", building_text(&worktree)))), "{case}");
        assert_eq!(readiness, CallReadiness::Building(worktree.clone()), "{case}");
        let reads = if ask { vec![(worktree, true)] } else { vec![] };
        assert_eq!(*builder.reads.lock().unwrap(), reads, "{case}");
    }
}

#[test]
fn zut_a_folder_over_the_ceiling_gets_the_lineage_message_before_the_builder() {
    use crate::builder::test_builder::RecordingBuilder;
    use ::server_core::anchor::RepoAnchor;

    let path = Path::new("/work/topic");
    let anchor = RepoAnchor { launch_dir: path.into(), root: path.into(), common_dir: None };
    let message = serde_json::json!({"message": ::server_core::protocol::lineage_guidance(path, 9)}).to_string();
    for (case, with_builder, cli_root) in [("no builder", false, None), ("mcp", true, None), ("cli", true, Some(path))] {
        let builder = Arc::new(RecordingBuilder::default());
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_lineage_check(Arc::new(|_| Some(9)));
        if with_builder {
            engine = engine.with_builder(builder.clone());
        }
        let mut readiness = CallReadiness::Ready;
        let note = index_gate_note_in(&engine, path, &anchor, cli_root, None, &mut readiness, true);
        assert_eq!(note, Some(ToolResult::text(message.as_str())), "{case}");
        assert_eq!((builder.asked(), readiness), (Vec::<String>::new(), CallReadiness::Ready), "{case}");
    }
}
