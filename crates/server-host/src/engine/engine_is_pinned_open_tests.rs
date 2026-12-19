// codechi:test rit
use super::Engine;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::path::Path;
use std::sync::Arc;

struct FakeBuilder { held: bool }

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::None { worktree: None, unbuilt: None }
    }
    fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
        self.held.then(|| ::builder::BuilderFreshness {
            root: root.to_string_lossy().into_owned(), watching: true, caught_up: true, degraded_reason: None,
            recovering: false, pending_files: vec![],
        })
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn engine(held: bool) -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
        .with_builder(Arc::new(FakeBuilder { held }))
}

#[test]
fn zut_not_in_table_is_not_pinned_open_even_if_builder_is_fresh() {
    let tmp = TempDir::new("pinned-not-open");
    assert!(!engine(true).is_pinned_open(&tmp.path));
}

#[test]
fn zut_in_table_without_freshness_is_not_pinned_open() {
    let tmp = TempDir::new("pinned-not-held");
    let engine = engine(false);
    engine.projects.open(&tmp.path).unwrap();
    assert!(!engine.is_pinned_open(&tmp.path));
}

#[test]
fn zut_in_table_and_fresh_is_pinned_open() {
    let tmp = TempDir::new("pinned-held");
    let engine = engine(true);
    engine.projects.open(&tmp.path).unwrap();
    assert!(engine.is_pinned_open(&tmp.path));
}
