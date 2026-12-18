// codechi:test rit
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use super::{PinnedOpenFailure, PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_error_reason_collapses_whitespace_and_trims() {
    let dir = TempDir::new("pinned-reason-whitespace");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err(PinnedOpenFailure::Failed(" \talpha\n \r beta  ".into())));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} not opened: alpha beta", root.display()
    )]);
}

#[test]
fn zut_reason_at_240_characters_is_not_truncated() {
    let dir = TempDir::new("pinned-reason-240");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err(PinnedOpenFailure::Failed("x".repeat(240))));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} not opened: {}", root.display(),
        concat!(
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
        )
    )]);
}

#[test]
fn zut_reason_over_240_characters_is_truncated_with_ellipsis() {
    let dir = TempDir::new("pinned-reason-241");
    let root = dir.join("root");
    indexed(&root);
    let deps = Arc::new(FakeDeps::new(vec![root.clone()]));
    deps.results.lock().unwrap().insert(root.clone(), Err(PinnedOpenFailure::Failed(format!("{}y", "x".repeat(240)))));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.logs.lock().unwrap(), vec![format!(
        "[Ting MCP] Pinned project {} not opened: {}", root.display(),
        concat!(
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx..."
        )
    )]);
}
