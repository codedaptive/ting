// codechi:test rit
use super::builder_slot::BuilderSlot;
use super::{BuilderOnDemand, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;

// The program does not exist: a test that started the builder would wait out the client's up wait, so each
// test proves that nothing was started by returning at once with the slot unchanged. The started path runs
// against the real binary in tests/server (`serve_real_tools`).
fn on_demand() -> BuilderOnDemand {
    BuilderOnDemand::new(Path::new("/nonexistent/ccting"), Path::new("/state"))
}

#[test]
fn release_and_stop_before_any_ensure_start_no_builder() {
    let builder = on_demand();
    builder.release(Path::new("/r"));
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle));
    builder.stop();
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
    builder.stop();
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
}

#[test]
fn fresh_sync_after_stop_answers_none() {
    let builder = on_demand();
    builder.stop();
    assert!(builder.sync(Path::new("/fresh/root")).is_none());
}

#[test]
fn sync_paths_after_stop_answers_none() {
    let builder = on_demand();
    builder.stop();
    assert!(builder.sync_paths(Path::new("/fresh/root"), &["src/a.rs".into()]).is_none());
}

#[test]
fn register_after_stop_answers_none() {
    let builder = on_demand();
    builder.stop();
    assert!(builder.register(Path::new("/r"), "/b", ::builder::registry::ProjectKind::Overlay, None).is_none());
}

#[test]
fn init_and_index_after_stop_answer_none_and_remove_index_answers_stopping() {
    let builder = on_demand();
    builder.stop();
    let root = Path::new("/r");
    let rows = [
        ("init", builder.init(root, Some(".cg")).is_none()),
        ("index", builder.index(root, None, true).is_none()),
    ];
    for (case, answered_none) in rows {
        assert!(answered_none, "{case}");
    }
    assert!(
        matches!(builder.remove_index(root, Some(".cg")), Some(Err(::watch_sync::WatchSyncError::Failed(m))) if m == "the index builder is stopping"),
        "remove_index after stop answers that the builder is stopping"
    );
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Stopped));
}

#[test]
fn maintenance_after_stop_answers_none() {
    let builder = on_demand();
    builder.stop();
    assert!(builder.run_maintenance().is_none());
}

#[test]
fn an_ensure_after_stop_starts_no_builder() {
    let builder = on_demand();
    builder.stop();
    assert_eq!(
        builder.ensure(Path::new("/r/src"), Path::new("/r")),
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    );
    builder.release(Path::new("/r"));
    assert!(matches!(
        *builder.slot.lock().unwrap(),
        BuilderSlot::Stopped
    ));
}

#[test]
fn status_reads_before_ensure_answer_none_and_leave_the_slot_idle() {
    let rows: [(&str, fn(&BuilderOnDemand, &Path) -> bool); 2] = [
        ("layer_state_in", |b, root| b.layer_state_in(root, None, false).is_none()),
        ("queue_place_in", |b, root| b.queue_place_in(root, None, false).is_none()),
    ];
    for (case, answers_none) in rows {
        let builder = on_demand();
        assert!(answers_none(&builder, Path::new("/r")), "{case}");
        assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle), "{case}");
    }
}

#[test]
fn freshness_before_ensure_or_after_stop_reads_nothing_and_starts_no_client() {
    let builder = on_demand();
    assert_eq!(builder.freshness(Path::new("/r")), None);
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle));
    builder.stop();
    assert_eq!(builder.freshness(Path::new("/r")), None);
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Stopped));
}

#[test]
fn folder_forms_on_an_idle_slot_read_nothing_and_after_stop_answer_none() {
    let builder = on_demand();
    let root = Path::new("/r");
    let folder = Some(".cg-alt");
    assert_eq!(builder.freshness_in(root, folder), None);
    builder.release_in(root, folder);
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Idle));
    builder.stop();
    let rows = [
        (
            "ensure_in",
            builder.ensure_in(Path::new("/r/src"), root, folder)
                == ProjectEnsureOutcome::None { worktree: None, unbuilt: None },
        ),
        ("freshness_in", builder.freshness_in(root, folder).is_none()),
        ("sync_in", builder.sync_in(root, folder).is_none()),
        ("sync_paths_in", builder.sync_paths_in(root, &["src/a.rs".into()], folder).is_none()),
        ("seed_in", builder.seed_in(root, folder).is_none()),
    ];
    for (case, answered_none) in rows {
        assert!(answered_none, "{case}");
    }
    builder.release_in(root, folder);
    assert!(matches!(*builder.slot.lock().unwrap(), BuilderSlot::Stopped));
}
