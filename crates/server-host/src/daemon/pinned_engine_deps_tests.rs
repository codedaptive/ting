// codechi:test rit
use super::pinned_engine::PinnedEngine;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use crate::pinned_open::PinnedOpenerDeps;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct HoldingBuilder {
    held: Mutex<HashSet<PathBuf>>,
}

impl ProjectBuilder for HoldingBuilder {
    fn ensure(&self, root: &Path, _: &Path) -> ProjectEnsureOutcome {
        self.held.lock().unwrap().insert(root.to_path_buf());
        ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
    }
    fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
        self.held.lock().unwrap().contains(root).then(|| ::builder::BuilderFreshness {
            root: root.to_string_lossy().into_owned(), watching: true, degraded_reason: None,
            recovering: false, pending_files: vec![],
        })
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn deps(tmp: &TempDir, builder: Option<Arc<HoldingBuilder>>) -> PinnedEngine {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let engine = match builder {
        Some(builder) => engine.with_builder(builder),
        None => engine,
    };
    PinnedEngine { engine: Arc::new(engine), state_dir: tmp.join("state") }
}

#[test]
fn zut_is_held_requires_a_builder_holding_the_root() {
    let tmp = TempDir::new("pinned-engine-held");
    let builder = Arc::new(HoldingBuilder::default());
    let pinned = deps(&tmp, Some(builder.clone()));
    assert!(!pinned.is_held(&tmp.path));
    builder.ensure(&tmp.path, &pinned.state_dir);
    assert!(pinned.is_held(&tmp.path));
    assert!(!deps(&tmp, None).is_held(&tmp.path));
}

#[test]
fn zut_open_holds_and_opens_the_root_so_it_then_counts_as_open() {
    let tmp = TempDir::new("pinned-engine-open");
    let builder = Arc::new(HoldingBuilder::default());
    let deps = deps(&tmp, Some(builder.clone()));
    assert!(!deps.is_open(&tmp.path));
    deps.open(&tmp.path).unwrap();
    assert!(deps.is_open(&tmp.path));
    assert_eq!(deps.engine.projects.roots(), vec![tmp.path.clone()]);
    assert!(builder.held.lock().unwrap().contains(&tmp.path));
}

#[test]
fn zut_without_a_builder_open_fails_and_the_root_is_not_open() {
    let tmp = TempDir::new("pinned-engine-no-builder");
    let deps = deps(&tmp, None);
    assert!(deps.open(&tmp.path).is_err());
    assert!(!deps.is_open(&tmp.path));
    assert!(deps.engine.projects.roots().is_empty());
}

#[test]
fn zut_a_state_dir_with_no_registry_lists_no_pinned_roots() {
    let tmp = TempDir::new("pinned-engine-no-registry");
    assert_eq!(deps(&tmp, None).list_pinned(), Ok(vec![]));
}
