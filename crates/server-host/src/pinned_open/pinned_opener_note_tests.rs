// codechi:test zit
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::{PinnedOpener, PinnedOpenerDeps};

// The shared fake also builds indexed roots, which these tests do not need.
#[allow(dead_code)]
#[path = "fake_deps_tests.rs"]
mod fake;
use fake::FakeDeps;

#[test]
fn zut_note_logs_a_reason_once_and_a_changed_reason_at_once() {
    let deps = Arc::new(FakeDeps::new(vec![]));
    let opener = PinnedOpener::new(deps.clone());
    let root = Path::new("/pinned/root");
    let mut last_logged = HashMap::new();
    opener.note(&mut last_logged, root, "skipped: no index".into());
    opener.note(&mut last_logged, root, "skipped: no index".into());
    opener.note(&mut last_logged, root, "not opened: denied".into());
    assert_eq!(*deps.logs.lock().unwrap(), vec![
        "[Ting MCP] Pinned project /pinned/root skipped: no index".to_owned(),
        "[Ting MCP] Pinned project /pinned/root not opened: denied".to_owned(),
    ]);
    assert_eq!(last_logged.get(root).map(String::as_str), Some("not opened: denied"));
}

#[test]
fn zut_note_keeps_each_roots_last_reason_apart() {
    let deps = Arc::new(FakeDeps::new(vec![]));
    let opener = PinnedOpener::new(deps.clone());
    let mut last_logged = HashMap::new();
    opener.note(&mut last_logged, Path::new("/a"), "skipped: no index".into());
    opener.note(&mut last_logged, Path::new("/b"), "skipped: no index".into());
    assert_eq!(*deps.logs.lock().unwrap(), vec![
        "[Ting MCP] Pinned project /a skipped: no index".to_owned(),
        "[Ting MCP] Pinned project /b skipped: no index".to_owned(),
    ]);
}
