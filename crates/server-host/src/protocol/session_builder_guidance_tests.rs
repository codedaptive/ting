// codechi:test rit
use super::session_builder_support_tests::{
    assert_text, building_text, call, ensures, marker, none, unbuilt_text, worktree_text, Harness,
    ProbeTool, HANDLER_TEXT,
};
use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::anchor::resolve_repo_anchor;
use crate::builder::test_builder::RecordingBuilder;
use crate::builder::ProjectBuilder;
use crate::builder::ProjectEnsureOutcome;
use crate::builder::UnbuiltDirectory;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use ::builder::BuilderFreshness;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[test]
fn rit_building_names_the_outcome_root_and_is_exact_success_text_without_running_the_tool() {
    let tmp = TempDir::new("ensure-building-note");
    let root = tmp.join("plain");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&root, None);
    h.outcome(ProjectEnsureOutcome::Building { root: root.clone() });
    assert_text(call(&h.session, &inside), &building_text(&root));
    assert_eq!(
        ensures(&h.builder),
        [format!("ensure {} {}", inside.display(), root.display())]
    );
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_only_a_decoded_rebuild_mode_record_at_the_outcome_root_bypasses_the_building_note() {
    let tmp = TempDir::new("ensure-building-rebuild-mode");
    let root = tmp.join("plain");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    // No index at the Building root: one there would answer the call itself (spec rule 56), so only the lock
    // record can decide between the note and the handler.
    let lock = writer_pid_path(&root, REBUILD_LOCK_FILE);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let h = Harness::new(&root, None);
    h.outcome(ProjectEnsureOutcome::Building { root: root.clone() });

    assert_text(call(&h.session, &inside), &building_text(&root));
    for raw in [
        "not JSON".to_string(),
        "rebuild".to_string(),
        json!({"mode": "rebuild"}).to_string(),
        json!({"pid": "bad", "mode": "rebuild"}).to_string(),
        json!({"pid": std::process::id(), "mode": "cold-build"}).to_string(),
        json!({"pid": std::process::id(), "mode": "seed"}).to_string(),
        json!({"pid": std::process::id(), "mode": "builder"}).to_string(),
    ] {
        std::fs::write(&lock, &raw).unwrap();
        assert_text(call(&h.session, &inside), &building_text(&root));
        assert_eq!(h.count(), 0, "{raw}");
    }
    std::fs::write(
        &lock,
        json!({"pid": std::process::id(), "mode": "rebuild"}).to_string(),
    )
    .unwrap();
    assert_eq!(
        read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().mode,
        "rebuild"
    );
    assert_text(call(&h.session, &inside), HANDLER_TEXT);
    assert_eq!(h.count(), 1);
}

#[test]
fn rit_an_explicit_none_worktree_gets_exact_guidance_for_the_requested_interior_path() {
    let tmp = TempDir::new("ensure-explicit-worktree-note");
    let worktree = tmp.join("named-worktree");
    let inside = tmp.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&tmp.path, None);
    h.outcome(ProjectEnsureOutcome::None {
        worktree: Some(worktree.clone()),
        unbuilt: None,
    });
    assert_text(
        call(&h.session, &inside),
        &worktree_text(&inside, &worktree),
    );
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_fieldless_none_finds_the_nearest_git_root_for_main_and_linked_worktree_interiors() {
    let tmp = TempDir::new("ensure-none-git-stat");
    let root = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    add_worktree(&root, &linked);
    assert!(root.join(".git").is_dir());
    assert!(linked.join(".git").is_file());
    let h = Harness::new(&root, None);
    for worktree in [&root, &linked] {
        let inside = worktree.join("src/deep");
        assert_text(call(&h.session, &inside), &worktree_text(&inside, worktree));
    }
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_fieldless_none_does_not_name_an_outer_repository_when_an_inner_git_entry_is_nearer() {
    let tmp = TempDir::new("ensure-none-nearest-git");
    let outer = init_repo(&tmp.join("outer"));
    let nested = init_repo(&outer.join("nested"));
    let inside = nested.join("src/deep");
    let h = Harness::new(&tmp.path, None);
    assert_text(call(&h.session, &inside), &worktree_text(&inside, &nested));
    assert_eq!(h.count(), 0);
}

#[cfg(unix)]
#[test]
fn rit_fieldless_none_finds_the_real_git_root_through_a_symlink_with_a_missing_tail() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("ensure-none-symlink-tail");
    let root = init_repo(&tmp.join("repo"));
    let alias = tmp.join("alias");
    symlink(root.join("src"), &alias).unwrap();
    let h = Harness::new(&tmp.path, None);
    for path in [alias.clone(), alias.join("not-created/tail")] {
        assert_text(call(&h.session, &path), &worktree_text(&path, &root));
    }
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_unbuilt_unsafe_and_failed_notes_are_exact_success_text_and_take_priority_over_worktree() {
    let tmp = TempDir::new("ensure-unbuilt-notes");
    let root = tmp.join("plain");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&root, None);
    // The empty reason follows the fork's truthiness check and names a failed build, not an empty refusal.
    for reason in [Some("your home directory"), None, Some("")] {
        h.outcome(ProjectEnsureOutcome::None {
            worktree: Some(tmp.join("must-not-win")),
            unbuilt: Some(UnbuiltDirectory {
                root: root.clone(),
                unsafe_reason: reason.map(str::to_owned),
            }),
        });
        assert_text(
            call(&h.session, &inside),
            &unbuilt_text(&inside, &root, reason),
        );
    }
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_later_ready_or_fieldless_none_clears_both_kinds_of_remembered_guidance() {
    let tmp = TempDir::new("ensure-clears-guidance");
    let inside = tmp.join("plain/src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&tmp.path, None);
    for next_is_ready in [false, true] {
        for was_unbuilt in [false, true] {
            let outcome = if was_unbuilt {
                ProjectEnsureOutcome::None {
                    worktree: None,
                    unbuilt: Some(UnbuiltDirectory {
                        root: tmp.path.clone(),
                        unsafe_reason: None,
                    }),
                }
            } else {
                ProjectEnsureOutcome::None {
                    worktree: Some(tmp.path.clone()),
                    unbuilt: None,
                }
            };
            h.outcome(outcome);
            let expected = if was_unbuilt {
                unbuilt_text(&inside, &tmp.path, None)
            } else {
                worktree_text(&inside, &tmp.path)
            };
            assert_text(call(&h.session, &inside), &expected);
            h.outcome(if next_is_ready {
                ProjectEnsureOutcome::Ready {
                    root: tmp.path.clone(),
                }
            } else {
                none()
            });
            let another = h.another_session(&tmp.path);
            assert_text(call(&another, &inside), HANDLER_TEXT);
        }
    }
    assert_eq!(h.count(), 4);
}

#[test]
fn rit_changing_none_metadata_replaces_the_other_guidance_kind_in_the_shared_engine() {
    let tmp = TempDir::new("ensure-replaces-guidance");
    let inside = tmp.join("plain/src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&tmp.path, None);
    let other = h.another_session(&tmp.path);
    h.outcome(ProjectEnsureOutcome::None {
        worktree: Some(tmp.path.clone()),
        unbuilt: None,
    });
    assert_text(
        call(&h.session, &inside),
        &worktree_text(&inside, &tmp.path),
    );
    h.outcome(ProjectEnsureOutcome::None {
        worktree: Some(tmp.join("ignored-worktree")),
        unbuilt: Some(UnbuiltDirectory {
            root: tmp.path.clone(),
            unsafe_reason: None,
        }),
    });
    assert_text(
        call(&other, &inside),
        &unbuilt_text(&inside, &tmp.path, None),
    );
    h.outcome(ProjectEnsureOutcome::None {
        worktree: Some(tmp.path.clone()),
        unbuilt: None,
    });
    assert_text(
        call(&h.session, &inside),
        &worktree_text(&inside, &tmp.path),
    );
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_an_own_index_that_appears_after_guidance_wins_over_either_remembered_note() {
    for unbuilt in [false, true] {
        let tmp = TempDir::new("ensure-index-appears-after");
        let root = init_repo(&tmp.join("repo"));
        let inside = root.join("src");
        let h = Harness::new(&root, Some(&root));
        h.outcome(if unbuilt {
            ProjectEnsureOutcome::None {
                worktree: None,
                unbuilt: Some(UnbuiltDirectory {
                    root: root.clone(),
                    unsafe_reason: None,
                }),
            }
        } else {
            ProjectEnsureOutcome::None {
                worktree: Some(root.clone()),
                unbuilt: None,
            }
        });
        let expected = if unbuilt {
            unbuilt_text(&inside, &root, None)
        } else {
            worktree_text(&inside, &root)
        };
        assert_text(call(&h.session, &inside), &expected);
        marker(&root);
        // The builder still reports none: disk selection, not a Ready reply, makes the index answerable.
        assert_text(call(&h.another_session(&root), &inside), HANDLER_TEXT);
        assert_eq!(ensures(&h.builder).len(), 2);
        assert_eq!(h.count(), 1);
    }
}

struct MaterializingBuilder {
    recording: Arc<RecordingBuilder>,
    root: PathBuf,
}

impl ProjectBuilder for MaterializingBuilder {
    fn ensure(&self, path: &Path, anchor: &Path) -> ProjectEnsureOutcome {
        marker(&self.root);
        self.recording.ensure(path, anchor)
    }

    fn freshness(&self, root: &Path) -> Option<BuilderFreshness> {
        self.recording.freshness(root)
    }

    fn release(&self, root: &Path) {
        self.recording.release(root);
    }

    fn stop(&self) {
        self.recording.stop();
    }
}

#[test]
fn rit_an_own_index_created_during_ensure_is_selected_before_remembered_none_guidance() {
    let tmp = TempDir::new("ensure-index-appears-during");
    let root = init_repo(&tmp.join("repo"));
    let recording = Arc::new(RecordingBuilder::default());
    *recording.outcome.lock().unwrap() = ProjectEnsureOutcome::None {
        worktree: None,
        unbuilt: Some(UnbuiltDirectory {
            root: root.clone(),
            unsafe_reason: None,
        }),
    };
    let builder = Arc::new(MaterializingBuilder {
        recording: recording.clone(),
        root: root.clone(),
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(ProbeTool {
        calls: calls.clone(),
        open_root: Some(root.clone()),
        recording: Some(recording.clone()),
        seen_ensures: Arc::new(Mutex::new(Vec::new())),
    }));
    let engine = Arc::new(
        Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder),
    );
    let session = Session::shared(Some(resolve_repo_anchor(&root)), &[], engine);
    assert_text(call(&session, &root.join("src")), HANDLER_TEXT);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(ensures(&recording).len(), 1);
}
