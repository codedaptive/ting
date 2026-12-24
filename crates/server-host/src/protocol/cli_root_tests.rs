// codechi:test zit
use super::cli_root::CliRoot;
use crate::engine::engine_ensure_start_tests::Probe;
use crate::engine::engine_registered_overlay_open_tests::overlay;
use ::shared::test_repo::TempDir;

#[test]
fn zut_pick_returns_building_while_the_registered_overlay_ensure_blocks() {
    for finished in [None, Some(false)] {
        let tmp = TempDir::new("cli-root-overlay");
        let root = tmp.path.canonicalize().unwrap();
        let state = root.join("state");
        let folder = Some(".named");
        let base = root.join("base");
        let path = store::location::database_path_in(&base, folder);
        let store = store::Store::open_writer(&path).unwrap();
        store.finish_index_job(&store::StoreBatch::default(), &[], 0).unwrap();
        store.close().unwrap();
        overlay(&state, &root, &base, folder, finished);
        let probe = Probe::new(Some(state));
        let start = root.clone();
        let picked = probe.prompt(move |engine| CliRoot::pick(engine, &start, false, folder));
        assert!(matches!(picked, CliRoot::Building(path) if path == root));
        probe.expect(&root, &root, folder);
    }
}

use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use server_core::projects::{OpenProjects, open_fake_project};
use server_core::protocol::{QueuePlace, ToolRegistry};
use std::path::Path;
use std::sync::Arc;

#[test]
fn status_picks_a_fenced_root_after_its_index_disappears() {
    let tmp = TempDir::new("status-uninit");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    engine.projects.release_fenced_in(&tmp.path, None, || {
        let picked = CliRoot::pick_without_builder(&engine, &tmp.path, true, None);
        assert!(matches!(picked, CliRoot::Ready(root) if root == tmp.path));
    });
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
            CliRoot::pick_without_builder(&engine, &tmp.path, true, folder)
        };
        match picked {
            CliRoot::Building(_) => assert!(building, "{case}"),
            CliRoot::Ready(_) => assert!(!building, "{case}"),
            CliRoot::Updating(_) => panic!("{case}: plain index classified as an overlay"),
            CliRoot::OverCeiling(..) => panic!("{case}: no lineage check given"),
            CliRoot::Missing => panic!("{case}: missed the index"),
        }
        assert_eq!(builder.ask.get().copied(), ask, "{case}");
        let ensures = if ensured { vec![(tmp.path.clone(), tmp.path.clone())] } else { vec![] };
        assert_eq!(*builder.ensures.lock().unwrap(), ensures, "{case}");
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
fn disk_root_reads_the_server_folder_index_when_the_request_names_none() {
    for (server_folder, building) in [(Some(".srv"), true), (None, false)] {
        let tmp = TempDir::new("cli-root-server-folder");
        let path = store::location::database_path_in(&tmp.path, Some(".srv"));
        store::Store::open_writer(&path).unwrap().close().unwrap();
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(Arc::new(Running));
        let picked = CliRoot::disk_root(&engine, tmp.path.clone(), None, true, server_folder);
        assert_eq!(matches!(picked, CliRoot::Building(_)), building, "{server_folder:?}");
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
        ("pick_without_builder", CliRoot::pick_without_builder(&engine, start, true, None)),
    ] {
        assert!(matches!(picked, CliRoot::OverCeiling(root, 9) if root == start), "{case}");
    }
}
