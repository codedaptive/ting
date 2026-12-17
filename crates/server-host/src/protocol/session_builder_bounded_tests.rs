// codechi:test rit
use super::session_builder_support_tests::{
    assert_text, call, unbuilt_text, worktree_text, Harness, HANDLER_TEXT,
};
use crate::builder::ProjectEnsureOutcome;
use crate::builder::UnbuiltDirectory;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::path::Path;

fn outcome(unbuilt: bool, root: &Path) -> ProjectEnsureOutcome {
    if unbuilt {
        ProjectEnsureOutcome::None {
            worktree: None,
            unbuilt: Some(UnbuiltDirectory {
                root: root.to_path_buf(),
                unsafe_reason: None,
            }),
        }
    } else {
        ProjectEnsureOutcome::None {
            worktree: Some(root.to_path_buf()),
            unbuilt: None,
        }
    }
}

fn note(unbuilt: bool, path: &Path, root: &Path) -> String {
    if unbuilt {
        unbuilt_text(path, root, None)
    } else {
        worktree_text(path, root)
    }
}

fn bounded_guidance(unbuilt: bool, replacement: bool) {
    let tmp = TempDir::new("ensure-guidance-map-cap");
    let h = Harness::new(&tmp.path, None);
    let original = tmp.join("original-note-root");
    h.outcome(outcome(unbuilt, &original));
    for i in 0..256 {
        let path = tmp.join(&format!("path-{i}"));
        assert_text(call(&h.session, &path), &note(unbuilt, &path, &original));
    }
    let key = tmp.join(if replacement { "path-255" } else { "path-256" });
    let updated = tmp.join("updated-note-root");
    h.outcome(outcome(unbuilt, &updated));
    assert_text(call(&h.session, &key), &note(unbuilt, &key, &updated));
    assert_eq!(h.count(), 0);

    // A decoded explicit rebuild bypasses ensure's metadata update. With no own index, the later
    // selection reads remembered guidance, making eviction observable without inspecting Engine's layout.
    let fence = tmp.join("explicit-rebuild");
    let lock = writer_pid_path(&fence, REBUILD_LOCK_FILE);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(
        &lock,
        json!({"pid": std::process::id(), "mode": "rebuild"}).to_string(),
    )
    .unwrap();
    assert_eq!(
        read_writer_lock(&fence, REBUILD_LOCK_FILE).unwrap().mode,
        "rebuild"
    );
    h.outcome(ProjectEnsureOutcome::Building { root: fence });
    let other = h.another_session(&tmp.path);
    assert_text(call(&other, &tmp.join("path-0")), HANDLER_TEXT);
    assert_text(call(&other, &key), &note(unbuilt, &key, &updated));
    assert_eq!(h.count(), 1);
}

#[test]
fn rit_the_worktree_map_clears_at_256_before_a_new_key() {
    bounded_guidance(false, false);
}

#[test]
fn rit_the_worktree_map_clears_at_256_even_before_replacing_an_existing_key() {
    bounded_guidance(false, true);
}

#[test]
fn rit_the_unbuilt_map_clears_at_256_before_a_new_key() {
    bounded_guidance(true, false);
}

#[test]
fn rit_the_unbuilt_map_clears_at_256_even_before_replacing_an_existing_key() {
    bounded_guidance(true, true);
}
