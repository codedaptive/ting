// codechi:test zit
use super::{
    resolve_explore_file_limits::resolve_explore_file_limits,
    start_explore_diagnostics::start_explore_diagnostics,
};
use crate::explore::diagnostics::get_explore_output_budget;
use serde_json::json;

#[test]
fn controller_instrumentation_forwards_the_fraction_not_either_integer_cap() {
    let args = json!({"maxFiles":2.5});
    let limits = resolve_explore_file_limits(args.as_object().unwrap(), 4).unwrap();
    assert_eq!((limits.pin_cap, limits.allocation_cap), (3, 2));
    let diagnostics = start_explore_diagnostics(
        Some("json"),
        "query",
        "/project",
        get_explore_output_budget(3),
        &limits,
        3,
        None,
    )
    .unwrap();
    assert_eq!(
        diagnostics.build_report("", 0, 0, 0)["budget"]["maxFiles"],
        json!(2.5)
    );
}

#[test]
fn whole_limits_keep_integer_json_and_disabled_debug_creates_no_instrument() {
    let args = json!({"maxFiles":2});
    let limits = resolve_explore_file_limits(args.as_object().unwrap(), 4).unwrap();
    let diagnostics = start_explore_diagnostics(
        Some("json"),
        "query",
        "/project",
        get_explore_output_budget(3),
        &limits,
        3,
        None,
    )
    .unwrap();
    assert_eq!(
        diagnostics.build_report("", 0, 0, 0)["budget"]["maxFiles"].as_u64(),
        Some(2)
    );
    assert!(start_explore_diagnostics(
        None,
        "query",
        "/project",
        get_explore_output_budget(3),
        &limits,
        3,
        None
    )
    .is_none());
}
