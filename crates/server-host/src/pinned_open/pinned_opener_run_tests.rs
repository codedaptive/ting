// codechi:test zut
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use super::{PinnedOpenFailure, PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_run_never_retries_a_failed_open_but_keeps_opening_other_roots() {
    let dir = TempDir::new("pinned-run-failure");
    let failed = dir.join("failed");
    let good = dir.join("good");
    indexed(&failed);
    indexed(&good);
    let deps = Arc::new(FakeDeps::new(vec![failed.clone(), good.clone()]));
    let opener = PinnedOpener::new(deps.clone());
    deps.results.lock().unwrap().insert(failed.clone(), Err(PinnedOpenFailure::Building("building".into())));
    opener.run();
    deps.results.lock().unwrap().insert(failed.clone(), Ok(()));
    opener.run();
    opener.run();
    assert_eq!(*deps.opens.lock().unwrap(), vec![failed.clone(), good.clone(), good.clone(), good]);
    assert_eq!(
        *deps.logs.lock().unwrap(),
        vec![format!("[Ting MCP] Pinned project {} not opened: building", failed.display())]
    );
}

#[test]
fn zut_run_forgets_a_failed_root_whose_held_reopen_succeeds_so_it_reopens_it_after_a_close() {
    let dir = TempDir::new("pinned-reopen-ok");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    let opener = PinnedOpener::new(deps.clone());
    deps.results.lock().unwrap().insert(root.clone(), Err(PinnedOpenFailure::Building("building".into())));
    opener.run();
    opener.run();
    deps.held.lock().unwrap().insert(root.clone());
    deps.results.lock().unwrap().insert(root.clone(), Ok(()));
    opener.run();
    assert_eq!(opener.last_logged.lock().unwrap().get(&root), None);
    assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); 2]);
    opener.run();
    assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); 3]);
    deps.already_open.lock().unwrap().insert(root.clone());
    opener.run();
    assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); 3]);
}

#[test]
fn zut_run_reopens_a_failed_root_once_when_its_build_finishes_and_forgets_it_once_found_open() {
    let building = || PinnedOpenFailure::Building("building".into());
    for (name, failure, finished_at_failure, held, logged, opens) in [
        ("finished but still failing", building(), false, true, Some("not opened: building"), 2),
        ("never finished", building(), false, false, Some("not opened: building"), 1),
        ("already finished when it failed", building(), true, true, Some("not opened: building"), 1),
        ("finished after a real open failure", PinnedOpenFailure::Failed("refused".into()), false, true, Some("not opened: refused"), 1),
    ] {
        let dir = TempDir::new("pinned-reopen");
        let root = dir.join("root");
        indexed(&root);
        let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
        let opener = PinnedOpener::new(deps.clone());
        deps.results.lock().unwrap().insert(root.clone(), Err(failure));
        if finished_at_failure {
            deps.held.lock().unwrap().insert(root.clone());
        }
        opener.run();
        opener.run();
        assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone()], "{name}");
        if held {
            deps.held.lock().unwrap().insert(root.clone());
        }
        opener.run();
        assert_eq!(opener.last_logged.lock().unwrap().get(&root).map(String::as_str), logged, "{name}");
        opener.run();
        opener.run();
        assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); opens], "{name}");
        deps.already_open.lock().unwrap().insert(root.clone());
        opener.run();
        assert_eq!(opener.last_logged.lock().unwrap().get(&root), None, "{name}");
        assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); opens], "{name}");
        deps.already_open.lock().unwrap().clear();
        deps.held.lock().unwrap().clear();
        deps.results.lock().unwrap().insert(root.clone(), Ok(()));
        opener.run();
        assert_eq!(*deps.opens.lock().unwrap(), vec![root.clone(); opens + 1], "{name}");
    }
}

#[test]
fn zut_run_forgets_only_the_log_entries_of_roots_no_longer_pinned() {
    let dir = TempDir::new("pinned-run-forget");
    let kept = dir.join("kept");
    let dropped = PathBuf::from("/no/longer/pinned");
    let deps = Arc::new(FakeDeps::new(vec![kept.clone()]));
    let opener = PinnedOpener::new(deps.clone());
    {
        let mut last_logged = opener.last_logged.lock().unwrap();
        last_logged.insert(kept.clone(), "skipped: directory is gone".into());
        last_logged.insert(dropped.clone(), "skipped: no index".into());
    }
    opener.run();
    let last_logged = opener.last_logged.lock().unwrap();
    assert!(!last_logged.contains_key(&dropped));
    assert_eq!(last_logged.get(&kept).map(String::as_str), Some("skipped: directory is gone"));
    assert!(deps.logs.lock().unwrap().is_empty());
}

#[test]
fn zut_run_after_stop_opens_nothing() {
    let dir = TempDir::new("pinned-run-stopped");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root]));
    let opener = PinnedOpener::new(deps.clone());
    opener.stopped.store(true, Ordering::SeqCst);
    opener.run();
    assert!(deps.opens.lock().unwrap().is_empty());
}

#[test]
fn zut_run_leaves_the_flight_to_pass() {
    let dir = TempDir::new("pinned-run-flight");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    let opener = PinnedOpener::new(deps.clone());
    opener.run();
    assert_eq!(*deps.opens.lock().unwrap(), vec![root]);
    let flight = opener.flight.lock().unwrap();
    assert!(!flight.running);
    assert_eq!(flight.generation, 0);
}
