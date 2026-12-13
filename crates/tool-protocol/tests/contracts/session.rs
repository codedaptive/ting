use super::savings::Account;
use std::path::Path;
use std::sync::Mutex;
use tool_protocol::{FreshSync, FreshSyncError, SessionCall, ToolListing};

pub(super) struct Listing;

impl ToolListing for Listing {
    fn is_listed(&self, name: &str) -> bool {
        name == "node"
    }
}

struct Sync;

impl FreshSync for Sync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        Ok(3)
    }
}

#[test]
fn initial() {
    let slot = Mutex::new(None);
    for builder in [false, true] {
        let call = SessionCall::new(&slot, builder, &Listing);
        assert!(std::ptr::eq(call.session_state, &slot));
        assert_eq!(call.has_builder, builder);
        assert!(call.allowlist.is_listed("node"));
        assert!(!call.allowlist.is_listed("Node"));
        assert!(!call.allowlist.is_listed("other"));
        assert!(call.fresh_sync.is_none() && call.savings.is_none());
        assert!(call.cli_folder.is_none() && call.cli_index_root.is_none());
    }
}

#[test]
fn context() {
    let slot = Mutex::new(None);
    let account = Account::default();
    let root = Path::new("/repo");
    let call = SessionCall::new(&slot, false, &Listing);
    let call = call
        .with_cli_index_root(Path::new("/old"))
        .with_cli_folder(Some(" raw "))
        .with_fresh_sync(&Sync)
        .with_cli_index_root(root)
        .with_savings(&account);
    assert_eq!(call.cli_index_root, Some(root));
    assert_eq!(call.cli_folder, Some(" raw "));
    assert!(!call.has_builder);
    assert!(call.allowlist.is_listed("node"));
    assert!(std::ptr::eq(call.session_state, &slot));
    assert!(std::ptr::addr_eq(call.savings.unwrap(), &account));
    assert_eq!(call.fresh_sync.unwrap().sync_now(root), Ok(3));
    let call = call.with_cli_folder(Some(""));
    assert_eq!(call.cli_folder, Some(""));
    assert_eq!(call.with_cli_folder(None).cli_folder, None);
}
