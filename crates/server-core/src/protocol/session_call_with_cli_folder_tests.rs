// codechi:test zit
use super::SessionCall;
use crate::allowlist::ToolAllowlist;
use std::path::Path;
use std::sync::Mutex;

#[test]
fn carries_the_supplied_folder_and_preserves_the_session_context() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    for (folder, has_builder) in [(Some(".custom"), false), (Some(".custom"), true), (None, true)] {
        let call = SessionCall::new(&state, has_builder, &allowlist)
            .with_cli_index_root(Path::new("/cli/root"))
            .with_cli_folder(folder);
        let row = format!("folder={folder:?} has_builder={has_builder}");
        assert_eq!(call.cli_folder, folder, "{row}");
        assert_eq!(call.cli_index_root, Some(Path::new("/cli/root")), "{row}");
        assert!(std::ptr::eq(call.session_state, &state), "{row}");
        assert_eq!(call.has_builder, has_builder, "{row}");
        assert!(std::ptr::eq(call.allowlist, &allowlist), "{row}");
    }
}
