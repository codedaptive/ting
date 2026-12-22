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

#[test]
fn zit_rebuild_or_registry_pick_of_an_overlay_over_a_gone_base_fails_naming_it_and_asks_no_ensure() {
    for rebuild in [true, false] {
        let tmp = TempDir::new("cli-root-gone-base");
        let root = tmp.path.canonicalize().unwrap();
        let state = root.join("state");
        let base = root.join("base");
        overlay(&state, &root, &base, None, None);
        std::fs::remove_dir(&base).unwrap();
        let probe = Probe::new(Some(state));
        let start = root.clone();
        let picked = probe.prompt(move |engine| match rebuild {
            true => CliRoot::rebuild_root(engine, engine.builder.as_deref().unwrap(), start, None),
            false => CliRoot::pick(engine, &start, true, None),
        });
        let expected = format!("{} is gone", base.display());
        assert!(matches!(&picked, CliRoot::Failed(message) if *message == expected), "rebuild {rebuild}");
        probe.idle();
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
}

impl ProjectBuilder for Place {
    fn queue_place_in(&self, _: &Path, folder: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.ask.set(ask).unwrap();
        assert_eq!(folder, Some(".named"));
        assert!(!self.finished, "queried the queue for a finished index");
        self.place.clone()
    }
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { panic!("unexpected ensure") }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn base_first_build_requires_a_zero_count_and_an_active_job() {
    use QueuePlace::*;
    for (finished, place, building) in [
        (false, Some(Queued { jobs_ahead: 0, cold_builds_ahead: 0 }), true),
        (false, Some(Running), true),
        (false, Some(NotQueued), false),
        (false, None, false),
        (true, Some(Running), false),
    ] {
        let tmp = TempDir::new("cli-root-base");
        let folder = Some(".named");
        let path = store::location::database_path_in(&tmp.path, folder);
        let store = store::Store::open_writer(&path).unwrap();
        if finished {
            store.finish_index_job(&store::StoreBatch::default(), &[], 0).unwrap();
        }
        store.close().unwrap();
        let builder = Arc::new(Place { place, finished, ask: Default::default() });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        match CliRoot::pick(&engine, &tmp.path, true, folder) {
            CliRoot::Building(_) => assert!(building),
            CliRoot::Ready(_) => assert!(!building),
            CliRoot::Failed(message) => panic!("{message}"),
            CliRoot::Updating(_) => panic!("plain index classified as an overlay"),
            CliRoot::Missing => panic!("missed the index"),
        }
        if !finished {
            assert_eq!(builder.ask.get(), Some(&true));
        }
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
