use super::fixture::{assert_text, call, ensures, fresh, HANDLER_TEXT};
use super::harness::Harness;
use host_lock_index::writer_pid_path;
use host_lock_rebuild::REBUILD_LOCK_FILE;
use serde_json::{json, Value};
use builder_protocol::EnsureOutcome;
use shared::{test_repo::init_repo, test_support::TempDir};

#[test]
fn sessions_share_the_hold_until_it_is_lost_or_the_project_is_released() {
    let tmp = TempDir::new("ensure-first-open");
    let root = init_repo(&tmp.join("repo"));
    let h = Harness::new(&root, Some(&root));
    h.outcome(EnsureOutcome::Ready { root: root.to_string_lossy().into_owned() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));

    // A pushed hold is not enough: the server must first have opened the selected index itself.
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(h.engine.projects.roots(), [root.clone()]);
    let second = h.another_session(&root.join("src"));
    assert_text(call(&second, &root.join("src/deep")), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder), [format!("ensure {} {}", root.display(), root.display())]);
    assert_eq!(*h.seen_ensures.lock().unwrap(), [1, 1]);
    assert_eq!(h.count(), 2);

    *h.builder.fresh.lock().unwrap() = None;
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);

    let release = json!({
        "jsonrpc": "2.0", "id": 72, "method": "ccting/releaseProject", "params": {"root": root}
    });
    let released: Value = serde_json::from_str(&h.session.handle_line(&release.to_string()).unwrap()).unwrap();
    assert_eq!(released["result"], json!({"released": true}));
    assert!(h.engine.projects.roots().is_empty());
    assert!(h.builder.asked().contains(&format!("release {}", root.display())));
    // Even a last pushed freshness value still present after release cannot stand in for an open handle.
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 3);
}

#[test]
fn a_rebuild_pid_beside_a_cached_index_requires_ensure_even_with_a_pushed_hold() {
    let tmp = TempDir::new("ensure-rebuild-stat");
    let root = init_repo(&tmp.join("repo"));
    let h = Harness::new(&root, Some(&root));
    h.outcome(EnsureOutcome::Ready { root: root.to_string_lossy().into_owned() });
    *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    std::fs::create_dir_all(writer_pid_path(&root, REBUILD_LOCK_FILE).parent().unwrap()).unwrap();
    std::fs::write(writer_pid_path(&root, REBUILD_LOCK_FILE), b"not a decoded lock").unwrap();
    h.outcome(EnsureOutcome::Building { root: root.to_string_lossy().into_owned() });
    // The selected index is at the Building root, so the call answers from it (spec rule 56).
    assert_text(call(&h.session, &root), HANDLER_TEXT);
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 2);
}

#[test]
fn pinned_lifecycle() {
    use super::fixture::engine;
    use server_core_tools::protocol::ToolRegistry;
    use server_builder_fake::RecordingBuilder;
    use std::sync::Arc;

    let tmp = TempDir::new("pin");
    let root = &tmp.path;
    let engine = engine(ToolRegistry::new());
    assert!(engine.builder.is_none());
    assert!(engine.open_pinned(root).is_err());
    assert!(!engine.is_pinned_open(root));
    let builder = Arc::new(RecordingBuilder::default());
    let engine = engine.with_builder(builder.clone());
    *builder.outcome.lock().unwrap() = Some(EnsureOutcome::Building { root: root.to_string_lossy().into_owned() });
    assert!(engine.open_pinned(root).unwrap_err().contains(&root.display().to_string()));
    assert!(engine.projects.roots().is_empty());
    *builder.outcome.lock().unwrap() = Some(EnsureOutcome::Ready { root: root.to_string_lossy().into_owned() });
    engine.open_pinned(root).unwrap();
    assert_eq!(ensures(&builder), vec![format!("ensure {} {}", root.display(), root.display()); 2]);
    assert!(!engine.is_pinned_open(root));
    *builder.fresh.lock().unwrap() = Some(fresh(root));
    assert!(engine.is_pinned_open(&root.join(".")));
    engine.stop();
    engine.stop();
    assert!(!engine.is_pinned_open(root));
    assert!(engine.open_pinned(root).is_err());
    assert_eq!(builder.asked().last(), Some(&format!("release {}", root.display())));
    assert!(!builder.asked().contains(&"stop".to_owned()));
}
