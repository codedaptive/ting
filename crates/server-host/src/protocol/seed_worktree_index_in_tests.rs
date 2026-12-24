// codechi:test rit
use super::CallReadiness;
use super::seed_worktree_index_in::seed_worktree_index_in;
use super::session_builder_support_tests::{building_text, marker, Harness};
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::Path;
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
        assert_eq!(seed_worktree_index_in(&engine, &root, &anchor, Some(&root), Some(".custom"), &mut CallReadiness::Ready, true), None);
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
                let note = seed_worktree_index_in(&h.engine, &building, &anchor, None, None, &mut CallReadiness::Ready, ask);
                assert_eq!(note, Some(building_text(&building)), "{case}, ask={ask}");
                assert_eq!(*h.builder.queue_reads.lock().unwrap(), expected, "{case}, ask={ask}");
            }
            let notes = h.engine.builder_guidance.lock().unwrap();
            assert!(notes.unbuilt_directories.is_empty(), "{case}");
            assert!(notes.unseeded_worktrees.is_empty(), "{case}");
        }
    }
}

#[test]
fn zut_cli_and_mcp_return_the_overlay_note_while_ensure_blocks() {
    use crate::engine::engine_ensure_start_tests::Probe;
    use crate::engine::engine_registered_overlay_open_tests::overlay;

    for (cli, folder) in [(true, Some(".named")), (false, None)] {
        let tmp = TempDir::new("seed-overlay");
        let parent = tmp.path.canonicalize().unwrap();
        let root = parent.join("linked");
        std::fs::create_dir_all(root.join(".git")).unwrap();
        marker(&parent);
        let state = parent.join("state");
        overlay(&state, &root, &parent, folder, None);
        let probe = Probe::new(Some(state));
        let anchor = resolve_repo_anchor(&root);
        let anchor_root = anchor.root.clone();
        let path = root.clone();
        let answer = probe.prompt(move |engine| {
            seed_worktree_index_in(engine, &path, &anchor, cli.then_some(path.as_path()), folder, &mut CallReadiness::Ready, true)
        });
        assert_eq!(answer, Some(building_text(&root)), "cli={cli}");
        probe.expect(&root, &anchor_root, folder);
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
        let note = seed_worktree_index_in(&engine, path, &anchor, cli_root, None, &mut readiness, true);
        assert_eq!(note.as_deref(), Some(message.as_str()), "{case}");
        assert_eq!((builder.asked(), readiness), (Vec::<String>::new(), CallReadiness::Ready), "{case}");
    }
}
