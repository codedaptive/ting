// codechi:test zit
use super::cli_root::CliRoot;
use super::status_root::status_root;
use super::system_clock::SystemClock;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::deadline::Deadline;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliCommandRequest, LayerState, QueuePlace, ToolRegistry};
use ::shared::test_repo::TempDir;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

fn request(start: &Path, exact: bool) -> CliCommandRequest {
    serde_json::from_value(json!({
        "command": "status", "args": [], "launchDir": start, "start": start, "startIsRoot": exact,
    })).unwrap()
}

#[test]
fn status_root_checks_each_folder_once() {
    let tmp = TempDir::new("status-root-once");
    let src = tmp.join("src");
    let app = src.join("app");
    std::fs::create_dir_all(&app).unwrap();
    for (case, start, exact, expected) in [
        ("the root itself", &tmp.path, true, vec![tmp.path.clone()]),
        ("two folders below it", &app, false, vec![app.clone(), src.clone(), tmp.path.clone()]),
    ] {
        let checked = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let (root, seen) = (tmp.path.clone(), checked.clone());
        let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |dir: &Path, _: Option<&str>| {
            seen.lock().unwrap().push(dir.to_path_buf());
            dir == root
        }));
        let engine = Arc::new(Engine::new(ToolRegistry::new(), projects));
        let pick = status_root(&engine, &request(start, exact), &Deadline::unbounded());
        assert!(matches!(pick.root, CliRoot::Ready(root) if root == tmp.path), "{case}");
        assert_eq!(pick.reads, (None, None, vec![]), "{case}");
        assert_eq!(pick.built, Some(true), "{case}");
        assert_eq!(*checked.lock().unwrap(), expected, "{case}");
    }
}

#[test]
fn status_root_answers_by_the_deadline_when_the_pick_is_late() {
    use QueuePlace::{NotQueued, Queued};
    let queued = Some(Queued { jobs_ahead: 2, cold_builds_ahead: 0 });
    let mut failures = Vec::new();
    for (case, has_builder, start_known, layer, place, building) in [
        ("not built, queued", true, true, None, queued.clone(), true),
        ("not built, layer running", true, true, Some(LayerState::Running), None, true),
        ("not built, not queued", true, true, None, Some(NotQueued), false),
        ("not built, no builder", false, true, None, None, false),
        ("built answer never comes, queued", true, false, None, queued, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = TempDir::new("status-root-late");
            let start = tmp.path.clone();
            let (keep, gate) = mpsc::channel::<()>();
            let gate = Arc::new(Mutex::new(gate));
            let built_gate = gate.clone();
            let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |_: &Path, _: Option<&str>| {
                if !start_known {
                    let _ = built_gate.lock().unwrap().recv();
                }
                false
            }));
            let builder = Arc::new(Answers { layer: layer.clone(), place: place.clone(), reads: Mutex::default(), gate: None });
            let mut engine = Engine::new(ToolRegistry::new(), projects).with_vcs_root(Arc::new(move |_| {
                let _ = gate.lock().unwrap().recv();
                None
            }));
            engine.state_dir = Some(tmp.join("state"));
            if has_builder {
                engine = engine.with_builder(builder.clone());
            }
            let asked = request(&start, true);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let deadline = Deadline::after(Arc::new(SystemClock), Duration::from_millis(150));
                let _ = tx.send(status_root(&Arc::new(engine), &asked, &deadline));
            });
            let pick = rx.recv_timeout(Duration::from_secs(2)).expect("status waited on the pick");
            drop(keep);
            assert_eq!(pick.built, None, "{case}");
            if building {
                assert!(matches!(pick.root, CliRoot::Building(root) if root == start), "{case}");
            } else {
                assert!(matches!(pick.root, CliRoot::Ready(root) if root == start), "{case}");
            }
            assert_eq!(pick.reads, (layer, place, vec![]), "{case}");
            if has_builder {
                assert_eq!(*builder.reads.lock().unwrap(), vec![start], "{case}");
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn status_root_late_pick_finds_flat_index_above_start() {
    let tmp = TempDir::new("status-root-flat-parent");
    let start = tmp.join("src");
    std::fs::create_dir_all(&start).unwrap();
    let db = ::store::location::database_path_in(&tmp.path, None);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, b"").unwrap();
    let (keep, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |_: &Path, _: Option<&str>| {
        let _ = gate.lock().unwrap().recv();
        false
    }));
    let engine = Arc::new(Engine::new(ToolRegistry::new(), projects));
    let pick = status_root(&engine, &request(&start, false), &Deadline::after(Arc::new(SystemClock), Duration::from_millis(150)));
    drop(keep);
    assert!(matches!(pick.root, CliRoot::Ready(root) if root == tmp.path));
    assert_eq!(pick.reads, (None, None, vec!["layerBuild", "indexSync"]));
    assert_eq!(pick.built, None);
}

#[test]
fn status_root_late_lineage_over_ceiling_takes_precedence() {
    let tmp = TempDir::new("status-root-late-ceiling");
    let (keep, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_lineage_check(Arc::new(move |_: &Path| {
            let _ = gate.lock().unwrap().recv_timeout(Duration::from_millis(300));
            Some(3)
        })));
    let start = tmp.path.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let deadline = Deadline::after(Arc::new(SystemClock), Duration::from_millis(150));
        let _ = tx.send(status_root(&engine, &request(&start, true), &deadline));
    });
    let pick = rx.recv_timeout(Duration::from_secs(2)).expect("status waited on lineage");
    drop(keep);
    assert!(matches!(pick.root, CliRoot::OverCeiling(root, 3) if root == tmp.path));
    assert_eq!(pick.reads, Default::default());
    assert_eq!(pick.built, None);
}

struct Answers {
    layer: Option<LayerState>,
    place: Option<QueuePlace>,
    reads: Mutex<Vec<PathBuf>>,
    gate: Option<Mutex<mpsc::Receiver<()>>>,
}

impl ProjectBuilder for Answers {
    fn layer_state_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<LayerState> {
        assert!(!ask, "status asked the builder to queue");
        if let Some(gate) = &self.gate {
            let _ = gate.lock().unwrap().recv();
        }
        self.layer.clone()
    }
    fn queue_place_in(&self, root: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        assert!(!ask, "status asked the builder to queue");
        self.reads.lock().unwrap().push(root.to_path_buf());
        if let Some(gate) = &self.gate {
            let _ = gate.lock().unwrap().recv();
        }
        self.place.clone()
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("status queued a build") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn status_root_gives_an_unbuilt_folder_its_queued_first_build() {
    use QueuePlace::{NotQueued, Queued, Running};
    let queued = Some(Queued { jobs_ahead: 2, cold_builds_ahead: 0 });
    let mut failures = Vec::new();
    for (case, vcs_root, layer, place, expected) in [
        ("queued at the checkout root", Some("repo/app"), None, queued.clone(), "building"),
        ("layer running, not in the queue", Some("repo/app"), Some(LayerState::Running), Some(NotQueued), "building"),
        ("flat folder with a queued build", None, None, queued, "building"),
        ("flat folder with a running build", None, None, Some(Running), "building"),
        ("nothing queued", Some("repo/app"), None, Some(NotQueued), "missing"),
        ("no queue answer", Some("repo/app"), None, None, "missing"),
        ("a subfolder of a checkout", Some("repo"), None, Some(Running), "missing"),
        ("builder reads late at the checkout root", Some("repo/app"), None, None, "late"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = TempDir::new("status-root-unbuilt");
            let start = tmp.join("repo/app");
            std::fs::create_dir_all(&start).unwrap();
            let (keep, gate) = mpsc::channel();
            let builder = Arc::new(Answers {
                layer, place, reads: Mutex::default(),
                gate: (expected == "late").then(|| Mutex::new(gate)),
            });
            let vcs_root = vcs_root.map(|at| tmp.join(at));
            let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_builder(builder.clone())
                .with_vcs_root(Arc::new(move |_| vcs_root.clone()));
            engine.state_dir = Some(tmp.join("state"));
            let asked = request(&start, true);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let deadline = if expected == "late" {
                    Deadline::after(Arc::new(SystemClock), Duration::from_millis(150))
                } else {
                    Deadline::unbounded()
                };
                let _ = tx.send(status_root(&Arc::new(engine), &asked, &deadline));
            });
            let pick = rx.recv_timeout(Duration::from_secs(2)).expect("status waited on the builder");
            drop(keep);
            match pick.root {
                CliRoot::Building(root) => assert!((expected == "building" || expected == "late") && root == start, "{case}: {}", root.display()),
                CliRoot::Missing => assert_eq!(expected, "missing", "{case}: missed the first build"),
                CliRoot::Ready(_) | CliRoot::OverCeiling(..) => panic!("{case}"),
            }
            if expected == "late" {
                assert_eq!(pick.reads.2, vec!["layerBuild", "indexSync"], "{case}");
            } else {
                assert_eq!(*builder.reads.lock().unwrap(), vec![start], "{case}");
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
