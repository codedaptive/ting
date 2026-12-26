// codechi:test rit
use super::index_gate_note::index_gate_note;
use super::CallReadiness;
use super::index_gate_note_in::index_gate_note_in;
use super::session_builder_support_tests::{building_text, ensures, fresh, marker, none, unbuilt_text, Harness};
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::protocol::{ToolRegistry, ToolResult};
use crate::builder::ProjectEnsureOutcome;
use crate::builder::UnbuiltDirectory;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::host_lock::writer::writer_pid_path;
use ::store::location::REBUILD_LOCK_FILE;
use ::shared::test_repo::TempDir;
use serde_json::json;

#[test]
fn no_builder_leaves_dispatch_unchanged_without_recording_guidance() {
    let tmp = TempDir::new("seed-gate-no-builder");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    assert_eq!(index_gate_note(&engine, &tmp.join("missing"), &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), None);
    let notes = engine.builder_guidance.lock().unwrap();
    assert!(notes.unbuilt_directories.is_empty());
}

mod integration {
    use super::*;

    #[test]
    fn zit_building_does_not_clear_notes_and_explicit_rebuild_bypasses_only_the_building_note() {
        let tmp = TempDir::new("seed-gate-building-memory");
        let path = tmp.join("path");
        let h = Harness::new(&tmp.path, None);
        h.outcome(ProjectEnsureOutcome::None {
            unbuilt: Some(UnbuiltDirectory { root: tmp.path.clone(), unsafe_reason: None }),
        });
        let note = ToolResult::text(unbuilt_text(&path, &tmp.path, None));
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), Some(note.clone()));
        h.outcome(ProjectEnsureOutcome::Building { root: tmp.path.clone() });
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), Some(ToolResult::text(building_text(&tmp.path))));
        let lock = writer_pid_path(&tmp.path, REBUILD_LOCK_FILE);
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(lock, json!({"pid": std::process::id(), "mode": "rebuild"}).to_string()).unwrap();
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), Some(note));
        marker(&tmp.path);
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), None);
    }

    #[test]
    fn zit_a_builder_refusal_over_the_ceiling_answers_the_lineage_message() {
        let tmp = TempDir::new("seed-gate-ceiling");
        let path = tmp.join("path");
        let deep = tmp.join("deep");
        let h = Harness::new(&tmp.path, None);
        h.outcome(ProjectEnsureOutcome::OverCeiling { root: deep.clone(), levels: 10 });
        let message = json!({"message": ::server_core::protocol::lineage_guidance(&deep, 10)}).to_string();
        let note = index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true);
        assert_eq!(note, Some(ToolResult::text(message)));
        let notes = h.engine.builder_guidance.lock().unwrap();
        assert!(notes.unbuilt_directories.is_empty());
    }

    #[test]
    fn zit_fieldless_none_clears_plain_directory_guidance_in_the_shared_engine() {
        let tmp = TempDir::new("seed-gate-clear");
        let path = tmp.join("missing");
        let h = Harness::new(&tmp.path, None);
        h.outcome(ProjectEnsureOutcome::None { unbuilt: Some(UnbuiltDirectory { root: tmp.path.clone(), unsafe_reason: None }) });
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), Some(ToolResult::text(unbuilt_text(&path, &tmp.path, None))));
        h.outcome(none());
        assert_eq!(index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true), None);
        let notes = h.engine.builder_guidance.lock().unwrap();
        assert!(notes.unbuilt_directories.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn zit_an_unbuilt_sensitive_root_answers_the_refusal_as_an_error_result() {
        let tmp = TempDir::new("seed-gate-sensitive");
        let path = tmp.join("missing");
        let h = Harness::new(&tmp.path, None);
        h.outcome(ProjectEnsureOutcome::None {
            unbuilt: Some(UnbuiltDirectory { root: std::path::PathBuf::from("/etc"), unsafe_reason: None }),
        });
        let note = index_gate_note(&h.engine, &path, &resolve_repo_anchor(&tmp.path), &mut CallReadiness::Ready, true);
        let refusal = "Error: Refusing to operate on sensitive system directory: /etc";
        assert_eq!(note, Some(ToolResult { is_error: true, ..ToolResult::text(refusal) }));
    }

    #[test]
    fn zit_a_cli_index_root_is_ensured_as_itself_or_left_alone_and_never_answers_or_records_guidance() {
        let tmp = TempDir::new("seed-gate-cli-root");
        let outside = TempDir::new("seed-gate-cli-root-outside");
        let path = tmp.join("path");
        let picked = tmp.join("picked");
        let anchor = resolve_repo_anchor(&tmp.path);
        let ensure_root = vec![format!("ensure {} {}", picked.display(), anchor.root.display())];
        let unbuilt = ProjectEnsureOutcome::None {
            unbuilt: Some(UnbuiltDirectory { root: tmp.path.clone(), unsafe_reason: None }),
        };
        let building = ProjectEnsureOutcome::Building { root: picked.clone() };
        let rows = [
            ("inside the anchor, builder answers unbuilt", &picked, unbuilt.clone(), false, ensure_root.clone()),
            ("inside the anchor, builder answers none", &picked, none(), false, ensure_root.clone()),
            ("inside the anchor, builder answers building", &picked, building, false, ensure_root),
            ("outside the anchor", &outside.path, unbuilt.clone(), false, Vec::new()),
            ("already open and held", &picked, unbuilt, true, Vec::new()),
        ];
        for (case, cli_root, outcome, held, expected_ensures) in rows {
            let h = Harness::new(&tmp.path, None);
            h.outcome(outcome);
            if held {
                marker(cli_root);
                drop(h.engine.projects.open(cli_root).unwrap());
                *h.builder.fresh.lock().unwrap() = Some(fresh(cli_root));
            }
            assert_eq!(index_gate_note_in(&h.engine, &path, &anchor, Some(cli_root), None, &mut CallReadiness::Ready, true), None, "{case}");
            assert_eq!(ensures(&h.builder), expected_ensures, "{case}");
            let notes = h.engine.builder_guidance.lock().unwrap();
            assert!(notes.unbuilt_directories.is_empty(), "{case}");
        }
    }
}
