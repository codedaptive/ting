// codechi:test rit
use super::Engine;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::pinned_open::PinnedOpenFailure;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

struct FakeBuilder {
    outcome: ProjectEnsureOutcome,
    asked: Mutex<Vec<(PathBuf, PathBuf)>>,
    released: Mutex<Vec<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, root: &Path, anchor: &Path) -> ProjectEnsureOutcome {
        self.asked.lock().unwrap().push((root.to_path_buf(), anchor.to_path_buf()));
        self.outcome.clone()
    }
    fn release(&self, root: &Path) {
        self.released.lock().unwrap().push(root.to_path_buf());
    }
    fn stop(&self) {}
}

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

fn fake(outcome: ProjectEnsureOutcome) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { outcome, asked: Mutex::new(vec![]), released: Mutex::new(vec![]) })
}

#[test]
fn zut_ready_opens_root_after_ensuring_with_root_as_anchor() {
    let tmp = TempDir::new("pinned-ready");
    let builder = fake(ProjectEnsureOutcome::Ready { root: tmp.path.clone() });
    let engine = engine().with_builder(builder.clone());
    engine.open_pinned(&tmp.path).unwrap();
    assert_eq!(*builder.asked.lock().unwrap(), vec![(tmp.path.clone(), tmp.path.clone())]);
    assert_eq!(engine.projects.roots(), vec![tmp.path.clone()]);
}

#[test]
fn zut_none_outcome_still_opens_root() {
    let tmp = TempDir::new("pinned-none");
    let builder = fake(ProjectEnsureOutcome::None { worktree: None, unbuilt: None });
    let engine = engine().with_builder(builder.clone());
    engine.open_pinned(&tmp.path).unwrap();
    assert_eq!(*builder.asked.lock().unwrap(), vec![(tmp.path.clone(), tmp.path.clone())]);
    assert_eq!(engine.projects.roots(), vec![tmp.path.clone()]);
}

#[test]
fn zut_building_is_an_error_and_does_not_open() {
    let tmp = TempDir::new("pinned-building");
    let builder = fake(ProjectEnsureOutcome::Building { root: tmp.path.clone() });
    let engine = engine().with_builder(builder.clone());
    assert!(matches!(engine.open_pinned(&tmp.path), Err(PinnedOpenFailure::Building(_))));
    assert_eq!(*builder.asked.lock().unwrap(), vec![(tmp.path.clone(), tmp.path.clone())]);
    assert!(engine.projects.roots().is_empty());
}

#[test]
fn zut_without_builder_open_pinned_is_an_error() {
    let tmp = TempDir::new("pinned-no-builder");
    let engine = engine();
    assert_eq!(engine.open_pinned(&tmp.path), Err(PinnedOpenFailure::Failed("The server has no index builder.".into())));
    assert!(engine.projects.roots().is_empty());
}

#[test]
fn zut_closed_table_causes_error_and_releases_builder_hold() {
    let tmp = TempDir::new("pinned-closed");
    let builder = fake(ProjectEnsureOutcome::Ready { root: tmp.path.clone() });
    let engine = engine().with_builder(builder.clone());
    engine.projects.close_all();
    assert!(matches!(engine.open_pinned(&tmp.path), Err(PinnedOpenFailure::Failed(_))));
    assert_eq!(*builder.asked.lock().unwrap(), vec![(tmp.path.clone(), tmp.path.clone())]);
    assert_eq!(*builder.released.lock().unwrap(), vec![tmp.path.clone()]);
    assert!(engine.projects.roots().is_empty());
}

#[test]
fn zut_open_pinned_only_opens_finished_overlays_without_waiting_for_the_hold() {
    use super::engine_ensure_start_tests::Probe;
    use super::engine_registered_overlay_open_tests::overlay;

    for built in [false, true] {
        let tmp = TempDir::new("pinned-overlay");
        let root = tmp.path.canonicalize().unwrap();
        let state = root.join("state");
        overlay(&state, &root, &root.join("base"), None, built.then_some(true));
        let probe = Probe::new(Some(state));
        let path = root.clone();
        let answer = probe.prompt(move |e| e.open_pinned(&path));
        probe.expect(&root, &root, None);
        if built {
            assert_eq!(answer, Ok(()));
            assert_eq!(probe.engine.projects.roots(), [root]);
        } else {
            assert!(matches!(answer, Err(PinnedOpenFailure::Building(note)) if note.starts_with(&format!("Ting is building the index for {}.", root.display()))));
            assert!(probe.engine.projects.roots().is_empty());
        }
    }
}
