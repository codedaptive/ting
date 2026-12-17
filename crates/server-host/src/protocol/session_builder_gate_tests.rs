// codechi:test rit
use super::session_builder_support_tests::{
    assert_text, building_text, call, ensures, fresh, marker, Harness, HANDLER_TEXT,
};
use crate::builder::ProjectEnsureOutcome;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use ::store::location::database_path;
use serde_json::{json, Value};

#[test]
fn rit_ensures_before_the_first_open_then_another_session_reads_without_a_round_trip() {
    let tmp = TempDir::new("ensure-first-open");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));

    // A pushed hold is not enough: the server must first have opened the selected index itself.
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(h.engine.projects.roots(), [root.clone()]);
    let second = h.another_session(&root.join("src"));
    assert_text(call(&second, &root.join("src/deep")), HANDLER_TEXT);
    assert_eq!(
        ensures(&h.builder),
        [format!("ensure {} {}", root.display(), root.display())]
    );
    assert_eq!(*h.seen_ensures.lock().unwrap(), [1, 1]);
    assert_eq!(h.count(), 2);
}

#[test]
fn rit_losing_the_builders_hold_or_releasing_the_open_handle_requires_ensure_again() {
    let tmp = TempDir::new("ensure-lost-hold");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 1);

    *h.builder.fresh.lock().unwrap() = None;
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);

    let release = json!({
        "jsonrpc": "2.0", "id": 72, "method": "ccting/releaseProject", "params": {"root": root}
    });
    let released: Value =
        serde_json::from_str(&h.session.handle_line(&release.to_string()).unwrap()).unwrap();
    assert_eq!(released["result"], json!({"released": true}));
    assert!(h.engine.projects.roots().is_empty());
    assert!(h
        .builder
        .asked()
        .contains(&format!("release {}", root.display())));
    // Even a last pushed freshness value still present after release cannot stand in for an open handle.
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 3);
}

#[test]
fn rit_degraded_and_recovering_freshness_still_mean_held_not_another_ensure() {
    let tmp = TempDir::new("ensure-held-not-healthy");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);

    let mut degraded = fresh(&root);
    degraded.watching = false;
    degraded.degraded_reason = Some("watch limit reached".into());
    *h.builder.fresh.lock().unwrap() = Some(degraded);
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    let mut recovering = fresh(&root);
    recovering.recovering = true;
    recovering.pending_files.push("src/leaf.ts".into());
    *h.builder.fresh.lock().unwrap() = Some(recovering);
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 1);
    assert_eq!(h.count(), 3);
}

#[test]
fn rit_a_cached_handle_and_freshness_do_not_replace_an_actual_database_file() {
    let tmp = TempDir::new("ensure-needs-index-file");
    let root = tmp.join("plain");
    std::fs::create_dir_all(&root).unwrap();
    let h = Harness::new(&root, Some(&root));
    drop(h.engine.projects.open(&root).unwrap());
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    h.outcome(ProjectEnsureOutcome::Building { root: root.clone() });
    assert_text(call(&h.session, &root), &building_text(&root));
    // A directory named the index file is not an index either.
    std::fs::create_dir_all(database_path(&root)).unwrap();
    assert_text(call(&h.session, &root), &building_text(&root));
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 0);
}

#[test]
fn rit_a_rebuild_pid_beside_a_cached_index_requires_ensure_even_with_a_pushed_hold() {
    let tmp = TempDir::new("ensure-rebuild-stat");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    std::fs::write(
        writer_pid_path(&root, REBUILD_LOCK_FILE),
        b"not a decoded lock",
    )
    .unwrap();
    h.outcome(ProjectEnsureOutcome::Building { root: root.clone() });
    // The selected index is at the Building root, so the call answers from it (spec rule 56).
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 2);
}

#[test]
fn rit_a_git_entry_between_the_path_and_a_held_parent_index_still_asks_the_builder() {
    let tmp = TempDir::new("ensure-nested-git");
    let outer = init_repo(&tmp.join("outer"));
    marker(&outer);
    let h = Harness::new(&tmp.path, Some(&outer));
    h.outcome(ProjectEnsureOutcome::Ready {
        root: outer.clone(),
    });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&outer));
    assert_text(call(&h.session, &outer), HANDLER_TEXT);
    let nested = init_repo(&outer.join("nested"));
    let inside = nested.join("src/deep");
    h.outcome(ProjectEnsureOutcome::Building {
        root: nested.clone(),
    });
    assert_text(call(&h.session, &inside), &building_text(&nested));
    assert_eq!(
        ensures(&h.builder).last(),
        Some(&format!(
            "ensure {} {}",
            inside.display(),
            tmp.path.display()
        ))
    );
    assert_eq!(h.count(), 1);
}

#[test]
fn rit_a_git_file_below_a_held_parent_index_requires_the_linked_worktrees_own_build() {
    let tmp = TempDir::new("ensure-linked-below-index");
    let root = init_repo(&tmp.join("main"));
    marker(&root);
    let linked = root.join("linked");
    add_worktree(&root, &linked);
    assert!(linked.join(".git").is_file());
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    h.outcome(ProjectEnsureOutcome::Building {
        root: linked.clone(),
    });
    assert_text(
        call(&h.session, &linked.join("src")),
        &building_text(&linked),
    );
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 1);
}

#[test]
fn rit_a_subproject_index_does_not_shadow_the_worktrees_open_held_index() {
    let tmp = TempDir::new("ensure-subproject-selection");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let subproject = root.join("src");
    marker(&subproject);
    let h = Harness::new(&root, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_text(call(&h.session, &subproject.join("deep")), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 1);
    assert_eq!(h.engine.projects.roots(), [root]);
}

#[test]
fn rit_a_subproject_index_is_not_the_missing_worktree_roots_own_index() {
    let tmp = TempDir::new("ensure-subproject-only");
    let root = init_repo(&tmp.join("repo"));
    let subproject = root.join("src");
    marker(&subproject);
    let h = Harness::new(&root, Some(&subproject));
    drop(h.engine.projects.open(&subproject).unwrap());
    *h.builder.fresh.lock().unwrap() = Some(fresh(&subproject));
    h.outcome(ProjectEnsureOutcome::Building { root: root.clone() });
    assert_text(
        call(&h.session, &subproject.join("deep")),
        &building_text(&root),
    );
    assert_eq!(ensures(&h.builder).len(), 1);
    assert_eq!(h.count(), 0);
}

#[cfg(unix)]
#[test]
fn rit_real_and_symlink_spellings_with_a_missing_tail_share_the_held_index() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new("ensure-symlink-tail");
    let root = init_repo(&tmp.join("repo"));
    marker(&root);
    let alias = tmp.join("alias");
    symlink(root.join("src"), &alias).unwrap();
    let h = Harness::new(&tmp.path, Some(&root));
    h.outcome(ProjectEnsureOutcome::Ready { root: root.clone() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root.join("src")), HANDLER_TEXT);
    assert_text(call(&h.session, &alias), HANDLER_TEXT);
    assert_text(
        call(&h.session, &alias.join("not-created/tail")),
        HANDLER_TEXT,
    );
    assert_eq!(ensures(&h.builder).len(), 1);
    assert_eq!(h.count(), 3);
}

#[test]
fn rit_admission_gate_refused_outer_index_does_not_ensure() {
    let tmp = TempDir::new("admission-gate-refused");
    let outer = tmp.join("outer");
    let workspace = outer.join("workspace");
    std::fs::create_dir_all(workspace.join("svc")).unwrap();
    marker(&outer);
    let h = Harness::new(&workspace, None);
    h.outcome(ProjectEnsureOutcome::Ready { root: outer });

    assert_text(call(&h.session, &workspace.join("svc")), HANDLER_TEXT);
    assert_eq!(h.count(), 1);
    assert!(ensures(&h.builder).is_empty(), "refused index must not be held");
}

#[test]
fn rit_admission_gate_admitted_index_is_ensured() {
    let tmp = TempDir::new("admission-gate-admitted");
    let workspace = tmp.join("outer/workspace");
    std::fs::create_dir_all(workspace.join("svc")).unwrap();
    marker(&workspace);
    let h = Harness::new(&workspace, None);
    h.outcome(ProjectEnsureOutcome::Ready { root: workspace.clone() });
    let workspace_root = std::fs::canonicalize(&workspace).unwrap();
    let path = workspace_root.join("svc");

    assert_text(call(&h.session, &path), HANDLER_TEXT);
    assert_eq!(h.count(), 1);
    assert_eq!(
        ensures(&h.builder),
        [format!("ensure {} {}", path.display(), workspace_root.display())]
    );
}
