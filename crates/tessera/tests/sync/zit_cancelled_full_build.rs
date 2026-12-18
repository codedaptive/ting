// codechi:test zit

use ::builder::registry::ProjectKind;
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store, StoreError};

use crate::builder_process_support::{builder_log, client_options, job_ended_ok, wait_until, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

#[test]
fn zit_cancelled_full_build_leaves_no_full_index_in_the_overlay_folder() {
    let tree = temp_tree("cancelled-full-build-overlay");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    let gate = tree.root.join("gate");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    let mut opts = client_options(&state, LIMIT);
    opts.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    opts.envs.push(("CCTING_BUILDER_PROCESS_TEST_JOB_GATE".into(), gate.clone().into()));
    let guard = TestClient::start(opts);
    let client = guard.client.as_ref().unwrap();
    let root = layer.to_str().unwrap();
    let (cancelled, safe_after_cancel) = std::thread::scope(|scope| {
        scope.spawn(|| client.index(root, false));
        let started = wait_until(|| builder_log(&state).iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))));
        if started { client.register(root, base.to_str().unwrap(), ProjectKind::Overlay).unwrap(); }
        let cancelled = started && wait_until(|| builder_log(&state).iter().any(|line|
            line.ends_with(&format!(" job end cold-build {root} failed: cancelled by overlay registration"))));
        let db = database_path(&layer);
        let safe = !db.exists() || matches!(Store::open_reader(&db), Err(StoreError::OverlayNeedsBase { .. }));
        std::fs::write(&gate, "go").unwrap();
        (cancelled, safe)
    });
    assert!(cancelled, "spec 67: {:?}", builder_log(&state));
    assert!(safe_after_cancel, "spec 82: a full index survived cancellation");
    assert!(wait_until(|| job_ended_ok(&state, "open", root)), "spec 67, 82: {:?}", builder_log(&state));
    let error = Store::open_reader(&database_path(&layer)).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "spec 82: {error:?}");
}
