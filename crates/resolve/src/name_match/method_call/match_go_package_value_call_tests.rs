// codechi:test rit
//! A Go call through a package-level variable or constant (fork name-matcher.ts:26270-26306).

use super::match_go_package_value_call::match_go_package_value_call;
use crate::driver::go::GoMemo;
use crate::name_match::receiver_type::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE, SHADOW_LINE};
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;

#[test]
fn zut_match_go_package_value_call() {
    let (ctx, go) = (go_receiver_project(), GoMemo::default());
    // `None` leaves the call to the steps after it; `Some(None)` decides there is no edge.
    // An edge is `resolveMethodOnType` at 0.9 'instance-method' (fork :26304).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, &str, u32, Option<Option<(&str, f64, ResolvedBy)>>); 7] = [
        ("a var of an imported project type", "lg", "Save", RUN_LINE, Some(Some(("store_save", 0.9, by)))),
        ("a constant of the package's own type", "RoleA", "String", RUN_LINE, Some(Some(("role_string", 0.9, by)))),
        ("a value an outside package hands out", "errX", "Error", RUN_LINE, Some(None)),
        ("a var of a predeclared type", "count", "Save", RUN_LINE, Some(None)),
        ("a method the project type lacks", "lg", "Missing", RUN_LINE, None),
        ("a parameter hides the var", "lg", "Save", SHADOW_LINE, None),
        ("no package-level declaration", "nobody", "Save", RUN_LINE, None),
    ];
    for (label, receiver, method, line, want) in rows {
        let r = go_ref(&format!("{receiver}.{method}"), EdgeKind::Calls.into(), line);
        let got = match_go_package_value_call(receiver, method, &r, &ctx, &go);
        let got = got.as_ref().map(|found| found.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by)));
        assert_eq!(got, want, "{label}");
    }
}
