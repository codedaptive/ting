// codechi:test zit
use super::built_memo::BuiltMemo;
use super::cli_root::CliRoot;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::shared::test_repo::TempDir;
use server_core::projects::{OpenProjects, open_fake_project};
use server_core::protocol::{QueuePlace, ToolRegistry};
use std::path::Path;
use std::sync::Arc;

#[test]
fn status_picks_a_fenced_root_after_its_index_disappears() {
    let tmp = TempDir::new("status-uninit");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    engine.projects.release_fenced_in(&tmp.path, None, || {
        let picked = CliRoot::pick_without_builder(&engine, &tmp.path, true, None, 1, &BuiltMemo::default());
        assert!(matches!(picked, CliRoot::Ready(root) if root == tmp.path));
    });
}

#[test]
fn pick_answers_a_root_the_projects_call_built_without_a_ccting_db() {
    let tmp = TempDir::new("cli-root-built-check");
    let below = tmp.join("src/app");
    std::fs::create_dir_all(&below).unwrap();
    let root = tmp.path.clone();
    let projects = OpenProjects::new(open_fake_project(), None)
        .with_built_check(Arc::new(move |dir: &Path, _: Option<&str>| dir == root));
    let engine = Engine::new(ToolRegistry::new(), projects);
    for (case, start, exact, ready) in [
        ("the root itself", &tmp.path, true, true),
        ("a folder below it", &below, false, true),
        ("a folder below it, exact", &below, true, false),
    ] {
        match CliRoot::pick(&engine, start, exact, None) {
            CliRoot::Ready(root) => assert!(ready && root == tmp.path, "{case}: {}", root.display()),
            CliRoot::Missing => assert!(!ready, "{case}: missed the root"),
            CliRoot::Building(_) | CliRoot::OverCeiling(..) => panic!("{case}"),
        }
    }
}

struct Place {
    place: Option<QueuePlace>,
    finished: bool,
    ask: std::sync::OnceLock<bool>,
    ensures: std::sync::Mutex<Vec<(std::path::PathBuf, std::path::PathBuf)>>,
}

impl ProjectBuilder for Place {
    fn queue_place_in(&self, _: &Path, folder: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.ask.set(ask).unwrap();
        assert_eq!(folder, Some(".named"));
        assert!(!self.finished, "queried the queue for a finished index");
        self.place.clone()
    }
    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        assert_eq!(folder, Some(".named"));
        self.ensures.lock().unwrap().push((project_path.into(), anchor_root.into()));
        ProjectEnsureOutcome::Building { root: project_path.into() }
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn base_unfinished_index_reads_the_queue_then_ensures() {
    use QueuePlace::*;
    for (case, finished, command, place, building, ask, ensured) in [
        ("queued", false, true, Some(Queued { jobs_ahead: 0, cold_builds_ahead: 0 }), true, Some(true), false),
        ("running", false, true, Some(Running), true, Some(true), false),
        ("not queued", false, true, Some(NotQueued), true, Some(true), true),
        ("no queue answer", false, true, None, true, Some(true), true),
        ("finished", true, true, Some(Running), false, None, false),
        ("status", false, false, Some(NotQueued), true, None, false),
    ] {
        let tmp = TempDir::new("cli-root-base");
        let folder = Some(".named");
        let path = store::location::database_path_in(&tmp.path, folder);
        let store = store::Store::open_writer(&path).unwrap();
        if finished {
            store.finish_index_job(&store::StoreBatch::default(), &[], 0).unwrap();
        }
        store.close().unwrap();
        let builder = Arc::new(Place { place, finished, ask: Default::default(), ensures: Default::default() });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let picked = if command {
            CliRoot::pick(&engine, &tmp.path, true, folder)
        } else {
            CliRoot::pick_without_builder(&engine, &tmp.path, true, folder, 1, &BuiltMemo::default())
        };
        match picked {
            CliRoot::Building(_) => assert!(building, "{case}"),
            CliRoot::Ready(_) => assert!(!building, "{case}"),
            CliRoot::OverCeiling(..) => panic!("{case}: no lineage check given"),
            CliRoot::Missing => panic!("{case}: missed the index"),
        }
        assert_eq!(builder.ask.get().copied(), ask, "{case}");
        let ensures = if ensured { vec![(tmp.path.clone(), tmp.path.clone())] } else { vec![] };
        assert_eq!(*builder.ensures.lock().unwrap(), ensures, "{case}");
    }
}

#[derive(Default)]
struct Owed {
    called: std::sync::OnceLock<std::path::PathBuf>,
    none: bool,
}

impl ProjectBuilder for Owed {
    fn ensure_in(&self, root: &Path, anchor: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        assert_eq!(root, anchor);
        assert_eq!(folder, Some(".named"));
        self.called.set(root.to_path_buf()).unwrap();
        if self.none {
            ProjectEnsureOutcome::None { unbuilt: None }
        } else {
            ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
        }
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn owed_root_queues_once_only_for_an_ensuring_pick() {
    for (ensure, none) in [(true, false), (false, false), (true, true)] {
        let tmp = TempDir::new("cli-owed");
        super::owed_rebuild_root_tests::rebuild_lock(&tmp.path, 2_147_483_647);
        let builder = Arc::new(Owed { none, ..Owed::default() });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let picked = if ensure {
            CliRoot::pick(&engine, &tmp.path, true, Some(".named"))
        } else {
            CliRoot::pick_without_builder(&engine, &tmp.path, true, Some(".named"), 1, &BuiltMemo::default())
        };
        assert!(matches!(picked, CliRoot::Building(root) if root == tmp.path), "ensure={ensure}, none={none}");
        assert_eq!(builder.called.get(), ensure.then_some(&tmp.path), "ensure={ensure}, none={none}");
    }
}

struct Running;

impl ProjectBuilder for Running {
    fn queue_place_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        assert!(ask);
        Some(QueuePlace::Running)
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn disk_root_reads_the_default_folder_and_never_another_when_the_request_names_none() {
    for (written, building) in [(Some(".srv"), false), (None, true)] {
        let tmp = TempDir::new("cli-root-server-folder");
        let path = store::location::database_path_in(&tmp.path, written);
        store::Store::open_writer(&path).unwrap().close().unwrap();
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(Arc::new(Running));
        let picked = CliRoot::disk_root(&engine, tmp.path.clone(), None, true);
        assert_eq!(matches!(picked, CliRoot::Building(_)), building, "{written:?}");
    }
}

#[test]
fn zut_pick_answers_over_ceiling_before_any_other_work() {
    let start = Path::new("/work/topic");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_builder(Arc::new(Running))
        .with_lineage_check(Arc::new(|_| Some(9)));
    for (case, picked) in [
        ("pick", CliRoot::pick(&engine, start, false, None)),
    ] {
        assert!(matches!(picked, CliRoot::OverCeiling(root, 9) if root == start), "{case}");
    }
}
