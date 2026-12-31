// codechi:test zit
use super::{FreshSync, FreshSyncError, SessionCall};
use crate::allowlist::ToolAllowlist;
use std::path::Path;
use std::sync::Mutex;

struct FakeSync;

impl FreshSync for FakeSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(3)
    }
}

#[test]
fn carries_the_supplied_root_and_preserves_the_session_context() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    let sync = FakeSync;
    for (has_builder, with_sync) in [(false, false), (true, false), (true, true)] {
        let base = SessionCall::new(&state, has_builder, &allowlist);
        let base = if with_sync { base.with_fresh_sync(&sync) } else { base };
        let call = base.with_cli_index_root(Path::new("/cli/root"));
        let row = format!("has_builder={has_builder} with_sync={with_sync}");
        assert_eq!(call.cli_index_root, Some(Path::new("/cli/root")), "{row}");
        assert!(std::ptr::eq(call.session_state, &state), "{row}");
        assert_eq!(call.has_builder, has_builder, "{row}");
        assert!(std::ptr::eq(call.allowlist, &allowlist), "{row}");
        let synced = call.fresh_sync.map(|s| s.sync_now(Path::new("/cli/root")));
        assert_eq!(synced, with_sync.then_some(Ok(3)), "{row}");
    }
}
