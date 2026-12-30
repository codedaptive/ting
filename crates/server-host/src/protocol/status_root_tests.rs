// codechi:test zit
use super::cli_root::CliRoot;
use super::status_root::status_root;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::deadline::{Clock, Deadline, SystemClock};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliCommandRequest, LayerState, QueuePlace, ToolRegistry};
use ::shared::test_repo::{git, TempDir};
use ::store::registry::RegistryState;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

struct FakeClock(Instant);

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        self.0
    }
}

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
fn status_root_reads_the_registry_once() {
    let tmp = TempDir::new("status-root-registry");
    for (case, built, late) in [("built", true, false), ("missing", false, false), ("late", false, true)] {
        let (keep, gate) = mpsc::channel::<()>();
        let gate = Mutex::new(gate);
        let calls = Arc::new(AtomicI64::new(0));
        let reads = calls.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_status_registry(Arc::new(move || Some(RegistryState {
                graphs: vec![], branches: vec![], own_layers: vec![], jobs: vec![], leases: vec![],
                rebuilt_at: Some(reads.fetch_add(1, Ordering::SeqCst) + 41),
            })))
            .with_built_check(Arc::new(move |_: &Path, _: Option<&str>| {
                if late {
                    let _ = gate.lock().unwrap().recv();
                }
                built
            }));
        let engine = Arc::new(Engine::new(ToolRegistry::new(), projects));
        let deadline = if late {
            Deadline::after(Arc::new(SystemClock), Duration::from_millis(150))
        } else {
            Deadline::unbounded()
        };
        let pick = status_root(&engine, &request(&tmp.path, true), &deadline);
        drop(keep);
        assert_eq!(matches!(pick.root, CliRoot::Missing), case == "missing", "{case}");
        assert_eq!(pick.registry.and_then(|state| state.rebuilt_at), Some(41), "{case}");
        assert_eq!(calls.load(Ordering::SeqCst), 1, "{case}");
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
fn status_root_never_waits_on_the_layered_bound() {
    let mut failures = Vec::new();
    for (case, late, exact, repo_index, expected, lineage) in [
        ("late, index at git root", true, false, true, "repo", true),
        ("late, no index inside git root", true, false, false, "missing", false),
        ("in time, exact", false, true, false, "start", false),
        ("in time, below git root, index above it", false, false, false, "missing", false),
        ("in time, index at git root", false, false, true, "repo", true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = TempDir::new("status-root-lineage-slow");
            let repo = tmp.join("repo");
            let nested = repo.join("src");
            std::fs::create_dir_all(&nested).unwrap();
            git(&repo, &["init", "-q"]);
            for dir in std::iter::once(&tmp.path).chain(repo_index.then_some(&repo)) {
                let db = ::store::location::database_path_in(dir, None);
                std::fs::create_dir_all(db.parent().unwrap()).unwrap();
                std::fs::write(db, b"").unwrap();
            }
            let start = if exact { tmp.path.clone() } else { nested };
            let (keep_lineage, lineage_gate) = mpsc::channel::<()>();
            let lineage_gate = Mutex::new(lineage_gate);
            let (keep_built, built_gate) = mpsc::channel::<()>();
            let built_gate = Mutex::new(built_gate);
            let root = tmp.path.clone();
            let indexed_repo = repo.clone();
            let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |dir: &Path, _: Option<&str>| {
                if late {
                    let _ = built_gate.lock().unwrap().recv();
                }
                dir == root || (repo_index && dir == indexed_repo)
            }));
            let engine = Engine::new(ToolRegistry::new(), projects).with_layered_levels(Arc::new(move |_: &Path| {
                let _ = lineage_gate.lock().unwrap().recv();
                1
            }));
            let asked = request(&start, exact);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let deadline = if exact {
                    Deadline::unbounded()
                } else {
                    Deadline::after(Arc::new(SystemClock), Duration::from_millis(150))
                };
                let _ = tx.send(status_root(&Arc::new(engine), &asked, &deadline));
            });
            let answer = rx.recv_timeout(Duration::from_secs(2));
            drop(keep_lineage);
            drop(keep_built);
            let pick = answer.expect("status waited on the layered bound");
            match pick.root {
                CliRoot::Ready(root) if expected == "repo" => assert_eq!(root, repo, "{case}"),
                CliRoot::Ready(root) if expected == "start" => assert_eq!(root, start, "{case}"),
                CliRoot::Missing if expected == "missing" => {},
                _ => panic!("{case}: wrong root"),
            }
            assert_eq!(pick.reads.2.contains(&"lineage"), lineage, "{case}");
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn status_root_bounds_the_lineage_check_by_the_deadline() {
    let mut failures = Vec::new();
    for (case, slow, late, over, missing) in [
        ("lineage slow, pick in time", true, false, false, false),
        ("lineage slow, pick late", true, true, false, false),
        ("over the ceiling in time", false, false, true, false),
        ("missing index, over the ceiling in time", false, false, true, true),
        ("missing index, lineage slow", true, false, false, true),
        ("missing index, lineage read in time", false, false, false, true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = TempDir::new("status-lineage-deadline");
            let start = tmp.path.clone();
            let (keep_lineage, lineage_gate) = mpsc::channel::<()>();
            let lineage_gate = Mutex::new(lineage_gate);
            let (keep_built, built_gate) = mpsc::channel::<()>();
            let built_gate = Mutex::new(built_gate);
            let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |_: &Path, _: Option<&str>| {
                if late {
                    let _ = built_gate.lock().unwrap().recv();
                }
                !missing
            }));
            let engine = Engine::new(ToolRegistry::new(), projects).with_lineage_check(Arc::new(move |_: &Path| {
                if slow {
                    let _ = lineage_gate.lock().unwrap().recv();
                }
                over.then_some(9)
            }));
            let asked = request(&start, true);
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let deadline = if over {
                    Deadline::unbounded()
                } else if missing {
                    Deadline::after(Arc::new(FakeClock(Instant::now())), Duration::from_millis(150))
                } else {
                    Deadline::after(Arc::new(SystemClock), Duration::from_millis(150))
                };
                let _ = tx.send(status_root(&Arc::new(engine), &asked, &deadline));
            });
            let answer = rx.recv_timeout(Duration::from_secs(2));
            drop(keep_lineage);
            drop(keep_built);
            let pick = answer.expect("status waited on lineage");
            if over {
                assert!(matches!(pick.root, CliRoot::OverCeiling(root, 9) if root == start), "{case}");
            } else {
                if missing {
                    assert!(matches!(pick.root, CliRoot::Missing), "{case}");
                    assert_eq!(pick.reads.2.contains(&"lineage"), slow, "{case}");
                } else {
                    assert!(matches!(pick.root, CliRoot::Ready(root) if root == start), "{case}");
                    assert!(pick.reads.2.contains(&"lineage"), "{case}");
                }
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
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

mod integration {
    use super::*;

    #[test]
    fn status_root_gives_an_unbuilt_folder_its_queued_first_build() {
        use QueuePlace::{NotQueued, Queued, Running};
        let queued = Some(Queued { jobs_ahead: 2, cold_builds_ahead: 0 });
        let mut failures = Vec::new();
        for (case, vcs_root, layer, place, late, expected) in [
            ("queued at the checkout root", Some("repo/app"), None, queued.clone(), false, "building"),
            ("layer running, not in the queue", Some("repo/app"), Some(LayerState::Running), Some(NotQueued), false, "building"),
            ("flat folder with a queued build", None, None, queued, false, "building"),
            ("flat folder with a running build", None, None, Some(Running), false, "building"),
            ("nothing queued", Some("repo/app"), None, Some(NotQueued), false, "missing"),
            ("no queue answer", Some("repo/app"), None, None, false, "missing"),
            ("a subfolder of a checkout", Some("repo"), None, Some(Running), false, "missing"),
            ("builder reads late at the checkout root", Some("repo/app"), None, None, true, "missing"),
        ] {
            let result = std::panic::catch_unwind(|| {
                let tmp = TempDir::new("status-root-unbuilt");
                let start = tmp.join("repo/app");
                std::fs::create_dir_all(&start).unwrap();
                let (keep, gate) = mpsc::channel();
                let builder = Arc::new(Answers {
                    layer, place, reads: Mutex::default(),
                    gate: late.then(|| Mutex::new(gate)),
                });
                let vcs_root = vcs_root.map(|at| tmp.join(at));
                let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                    .with_builder(builder.clone())
                    .with_vcs_root(Arc::new(move |_| vcs_root.clone()));
                engine.state_dir = Some(tmp.join("state"));
                let asked = request(&start, true);
                let (tx, rx) = mpsc::channel();
                std::thread::spawn(move || {
                    let deadline = if late {
                        Deadline::after(Arc::new(SystemClock), Duration::from_millis(150))
                    } else {
                        Deadline::unbounded()
                    };
                    let _ = tx.send(status_root(&Arc::new(engine), &asked, &deadline));
                });
                let pick = rx.recv_timeout(Duration::from_secs(2)).expect("status waited on the builder");
                drop(keep);
                match pick.root {
                    CliRoot::Building(root) => assert!(expected == "building" && root == start, "{case}: {}", root.display()),
                    CliRoot::Missing => assert_eq!(expected, "missing", "{case}: missed the first build"),
                    CliRoot::Ready(_) | CliRoot::OverCeiling(..) => panic!("{case}"),
                }
                if late {
                    assert_eq!(pick.reads, (None, None, vec![]), "{case}");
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
}
