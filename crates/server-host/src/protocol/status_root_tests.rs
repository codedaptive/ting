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
        let (picked, reads) = status_root(&engine, &request(start, exact), &Deadline::unbounded());
        assert!(matches!(picked, CliRoot::Ready(root) if root == tmp.path), "{case}");
        assert_eq!(reads, (None, None, vec![]), "{case}");
        assert_eq!(*checked.lock().unwrap(), expected, "{case}");
    }
}

#[test]
fn status_root_answers_by_the_deadline_when_the_pick_is_late() {
    let start = PathBuf::from("/work/late");
    let (_keep, gate) = mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let projects = OpenProjects::new(open_fake_project(), None).with_built_check(Arc::new(move |_: &Path, _: Option<&str>| {
        let _ = gate.lock().unwrap().recv();
        true
    }));
    let engine = Arc::new(Engine::new(ToolRegistry::new(), projects));
    let asked = request(&start, true);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let deadline = Deadline::after(Arc::new(SystemClock), Duration::ZERO);
        let _ = tx.send(status_root(&engine, &asked, &deadline));
    });
    let (picked, reads) = rx.recv_timeout(Duration::from_secs(1)).expect("status waited on the pick");
    assert!(matches!(picked, CliRoot::Ready(root) if root == start));
    assert_eq!(reads, (None, None, vec!["layerBuild", "indexSync"]));
}

struct Answers {
    layer: Option<LayerState>,
    place: Option<QueuePlace>,
    reads: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for Answers {
    fn layer_state_in(&self, _: &Path, _: Option<&str>, _: bool) -> Option<LayerState> {
        self.layer.clone()
    }
    fn queue_place_in(&self, root: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        assert!(!ask, "status asked the builder to queue");
        self.reads.lock().unwrap().push(root.to_path_buf());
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
    for (case, vcs_root, layer, place, building, asked) in [
        ("queued at the checkout root", Some("repo/app"), None, queued.clone(), true, true),
        ("layer running, not in the queue", Some("repo/app"), Some(LayerState::Running), Some(NotQueued), true, true),
        ("flat folder with a queued build", None, None, queued, true, true),
        ("flat folder with a running build", None, None, Some(Running), true, true),
        ("nothing queued", Some("repo/app"), None, Some(NotQueued), false, true),
        ("no queue answer", Some("repo/app"), None, None, false, true),
        ("a subfolder of a checkout", Some("repo"), None, Some(Running), false, false),
    ] {
        let tmp = TempDir::new("status-root-unbuilt");
        let start = tmp.join("repo/app");
        std::fs::create_dir_all(&start).unwrap();
        let builder = Arc::new(Answers { layer, place, reads: Mutex::default() });
        let vcs_root = vcs_root.map(|at| tmp.join(at));
        let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone())
            .with_vcs_root(Arc::new(move |_| vcs_root.clone()));
        engine.state_dir = Some(tmp.join("state"));
        let (picked, _) = status_root(&Arc::new(engine), &request(&start, true), &Deadline::unbounded());
        match picked {
            CliRoot::Building(root) => assert!(building && root == start, "{case}: {}", root.display()),
            CliRoot::Missing => assert!(!building, "{case}: missed the first build"),
            CliRoot::Ready(_) | CliRoot::OverCeiling(..) => panic!("{case}"),
        }
        let expected = if asked { vec![start] } else { vec![] };
        assert_eq!(*builder.reads.lock().unwrap(), expected, "{case}");
    }
}
