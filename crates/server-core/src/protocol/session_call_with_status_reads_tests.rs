// codechi:test zut
use super::{LayerState, SessionCall, StatusReads};
use crate::allowlist::ToolAllowlist;
use crate::deadline::Deadline;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[test]
fn lends_the_status_reads_and_preserves_the_session_context() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    let reads = StatusReads {
        deadline: Deadline::unbounded(),
        layer_state: Some(LayerState::Running),
        queue_place: None,
        not_read_in_time: vec!["indexSync"],
        rebuilding_or_removing: false,
        index_root: PathBuf::from("/repo"),
    };
    for has_builder in [false, true] {
        let call = SessionCall::new(&state, has_builder, &allowlist)
            .with_cli_index_root(Path::new("/cli/root"))
            .with_status_reads(&reads);
        let row = format!("has_builder={has_builder}");
        assert!(std::ptr::eq(call.status_reads.unwrap(), &reads), "{row}");
        assert_eq!(call.cli_index_root, Some(Path::new("/cli/root")), "{row}");
        assert!(std::ptr::eq(call.session_state, &state), "{row}");
        assert_eq!(call.has_builder, has_builder, "{row}");
        assert!(std::ptr::eq(call.allowlist, &allowlist), "{row}");
        assert_eq!(call.cli_folder, None, "{row}");
    }
}
