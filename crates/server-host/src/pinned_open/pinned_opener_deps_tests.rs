// codechi:test rit
use std::sync::Arc;

use ::shared::test_repo::TempDir;
use super::{PinnedOpenFailure, PinnedOpener, PinnedOpenerDeps};

#[path = "fake_deps_tests.rs"]
mod fake;
use fake::{indexed, FakeDeps};

#[test]
fn zut_an_opener_drives_its_deps_through_every_method() {
    let dir = TempDir::new("pinned-deps-methods");
    let held = dir.join("held");
    let failing = dir.join("failing");
    let gone = dir.join("gone");
    indexed(&held);
    indexed(&failing);
    let deps = Arc::new(FakeDeps::new(vec![held.clone(), failing.clone(), gone.clone()]));
    deps.already_open.lock().unwrap().insert(held);
    deps.results.lock().unwrap().insert(failing.clone(), Err(PinnedOpenFailure::Failed("refused".into())));
    PinnedOpener::new(deps.clone()).pass();
    assert_eq!(*deps.opens.lock().unwrap(), vec![failing.clone()]);
    assert_eq!(*deps.logs.lock().unwrap(), vec![
        format!("[Ting MCP] Pinned project {} not opened: refused", failing.display()),
        format!("[Ting MCP] Pinned project {} skipped: directory is gone", gone.display()),
    ]);
}
