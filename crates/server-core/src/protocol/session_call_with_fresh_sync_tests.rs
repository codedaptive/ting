// codechi:test zit
use super::{FreshSync, FreshSyncError, SessionCall};
use crate::allowlist::ToolAllowlist;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct FakeSync(Mutex<Vec<PathBuf>>);

impl FreshSync for FakeSync {
    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
        self.0.lock().unwrap().push(root.to_path_buf());
        Ok(7)
    }
}

#[test]
fn carries_the_supplied_handle_and_preserves_the_session_context() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    let sync = FakeSync(Mutex::new(Vec::new()));
    for has_builder in [false, true] {
        let call = SessionCall::new(&state, has_builder, &allowlist).with_fresh_sync(&sync);
        assert!(std::ptr::eq(call.session_state, &state));
        assert_eq!(call.has_builder, has_builder);
        assert!(std::ptr::eq(call.allowlist, &allowlist));
        assert_eq!(call.fresh_sync.unwrap().sync_now(Path::new("/fresh/root")), Ok(7));
    }
    assert_eq!(*sync.0.lock().unwrap(), [PathBuf::from("/fresh/root"), PathBuf::from("/fresh/root")]);
}
