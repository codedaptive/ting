// codechi:test zit
use std::sync::Mutex;

use super::SessionCall;
use crate::allowlist::ToolAllowlist;

#[test]
fn fresh_sync_cli_index_root_cli_folder_and_savings_default_to_none() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    for has_builder in [false, true] {
        let call = SessionCall::new(&state, has_builder, &allowlist);
        assert!(call.fresh_sync.is_none(), "fresh_sync, has_builder={has_builder}");
        assert_eq!(call.cli_index_root, None, "cli_index_root, has_builder={has_builder}");
        assert_eq!(call.cli_folder, None, "cli_folder, has_builder={has_builder}");
        assert!(call.savings.is_none(), "savings, has_builder={has_builder}");
    }
}

#[test]
fn preserves_the_session_state_reference() {
    let first = Mutex::new(None);
    let second = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };

    let first_call = SessionCall::new(&first, false, &allowlist);
    let second_call = SessionCall::new(&second, true, &allowlist);

    assert!(std::ptr::eq(first_call.session_state, &first));
    assert!(std::ptr::eq(second_call.session_state, &second));
}

#[test]
fn preserves_both_builder_values() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };

    assert!(!SessionCall::new(&state, false, &allowlist).has_builder);
    assert!(SessionCall::new(&state, true, &allowlist).has_builder);
}

#[test]
fn preserves_the_allowlist_reference() {
    let state = Mutex::new(None);
    let first = ToolAllowlist { names: None, told: false };
    let second = ToolAllowlist {
        names: Some(vec!["explore".to_owned()]),
        told: true,
    };

    let first_call = SessionCall::new(&state, false, &first);
    let second_call = SessionCall::new(&state, true, &second);

    assert!(std::ptr::eq(first_call.allowlist, &first));
    assert!(std::ptr::eq(second_call.allowlist, &second));
}
