// codechi:test rit
use super::daemon_housekeeping::DaemonHousekeeping;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// Holds every root it is asked to ensure and tells `asked` each one.
struct HoldingBuilder {
    held: Mutex<HashSet<PathBuf>>,
    asked: Mutex<mpsc::Sender<PathBuf>>,
}

impl ProjectBuilder for HoldingBuilder {
    fn ensure(&self, root: &Path, _: &Path) -> ProjectEnsureOutcome {
        self.held.lock().unwrap().insert(root.to_path_buf());
        let _ = self.asked.lock().unwrap().send(root.to_path_buf());
        ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
    }
    fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
        self.held.lock().unwrap().contains(root).then(|| ::builder::BuilderFreshness {
            root: root.to_string_lossy().into_owned(), watching: true, caught_up: true, degraded_reason: None,
            recovering: false, pending_files: vec![],
        })
    }
    fn release(&self, root: &Path) {
        self.held.lock().unwrap().remove(root);
    }
    fn stop(&self) {}
}

fn holding() -> (Arc<HoldingBuilder>, mpsc::Receiver<PathBuf>) {
    let (asked, received) = mpsc::channel();
    (Arc::new(HoldingBuilder { held: Mutex::new(HashSet::new()), asked: Mutex::new(asked) }), received)
}

fn engine(idle: Option<Duration>, builder: Option<Arc<HoldingBuilder>>) -> Arc<Engine> {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), idle));
    Arc::new(match builder {
        Some(builder) => engine.with_builder(builder),
        None => engine,
    })
}

fn indexed(root: &Path) {
    let db = ::store::location::database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, b"index").unwrap();
}

#[test]
fn zut_without_a_builder_the_pin_check_is_set_and_there_is_no_opener() {
    let tmp = TempDir::new("housekeeping-start-plain");
    let engine = engine(None, None);
    let housekeeping = DaemonHousekeeping::start(&tmp.path, &engine, None);
    assert!(housekeeping.opener.is_none());
    assert!(housekeeping.timer.is_none());
    assert!(!engine.projects.set_pin_check(Arc::new(|_: &Path| false)));
}

#[test]
fn zut_with_a_builder_there_is_an_opener_and_an_interval_starts_the_timer() {
    let tmp = TempDir::new("housekeeping-start-builder");
    let (builder, _asked) = holding();
    let engine = engine(None, Some(builder));
    let housekeeping = DaemonHousekeeping::start(&tmp.path, &engine, Some(Duration::from_secs(3600)));
    let opener = housekeeping.opener.as_ref().unwrap();
    opener.stop();
    housekeeping.timer.as_ref().unwrap().stop();
}

#[test]
fn zut_the_pass_releases_a_root_whose_directory_is_gone() {
    let tmp = TempDir::new("housekeeping-start-gone");
    let root = tmp.join("gone");
    std::fs::create_dir_all(&root).unwrap();
    let engine = engine(None, None);
    let housekeeping = DaemonHousekeeping::start(&tmp.path, &engine, None);
    engine.projects.open(&root).unwrap();
    std::fs::remove_dir(&root).unwrap();
    (housekeeping.pass)();
    assert!(engine.projects.roots().is_empty());
}

#[test]
fn rit_the_pass_closes_an_idle_unpinned_peer_keeps_the_pinned_root_and_runs_the_opener() {
    let tmp = TempDir::new("housekeeping-start-after-pass");
    let (root, peer, state) = (tmp.join("root"), tmp.join("peer"), tmp.join("state"));
    for dir in [&root, &peer, &state] {
        std::fs::create_dir_all(dir).unwrap();
    }
    indexed(&root);
    indexed(&peer);
    ::builder::registry::pin_project(&state, &root).unwrap();
    let (builder, asked) = holding();
    let engine = engine(Some(Duration::ZERO), Some(builder.clone()));
    let housekeeping = DaemonHousekeeping::start(&state, &engine, None);
    let opener = housekeeping.opener.clone().unwrap();
    assert_eq!(asked.recv().unwrap(), root);
    // The startup pass has begun, so this waits for it or finds it done; no other pass is pending after.
    opener.pass();
    engine.projects.open(&peer).unwrap();
    builder.held.lock().unwrap().remove(&root);
    (housekeeping.pass)();
    assert_eq!(asked.recv().unwrap(), root);
    opener.pass();
    assert_eq!(engine.projects.roots(), vec![root]);
    opener.stop();
}
