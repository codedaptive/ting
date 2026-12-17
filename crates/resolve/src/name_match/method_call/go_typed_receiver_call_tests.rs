// codechi:test rit
//! A Go call on a plain variable, decided by its declaration (fork name-matcher.ts:24508, :24577-24900).

use super::go_typed_receiver_call::go_typed_receiver_call;
use crate::driver::go::GoMemo;
use crate::name_match::receiver_type::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE};
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;

#[test]
fn zut_go_typed_receiver_call() {
    let (ctx, go) = (go_receiver_project(), GoMemo::default());
    // `None` leaves the call open; `Some(None)` decides there is no edge.
    // An edge is `resolveMethodOnType` at 0.9 'instance-method' (fork :24777, :24834-24842).
    let by = ResolvedBy::InstanceMethod;
    let rows: [(&str, &str, &str, Option<Option<(&str, f64, ResolvedBy)>>); 14] = [
        ("an imported function's result", "a", "Save", Some(Some(("store_save", 0.9, by)))),
        ("a composite literal", "b", "Save", Some(Some(("store_save", 0.9, by)))),
        ("declared through a package", "c", "Save", Some(Some(("store_save", 0.9, by)))),
        ("a same-package function's result", "g", "Save", Some(Some(("store_save", 0.9, by)))),
        ("asserted to a project interface", "l", "Save", Some(Some(("saver_save", 0.9, by)))),
        ("only a pattern reads it", "lg", "Save", Some(Some(("store_save", 0.9, by)))),
        ("asserted to an outside type", "f", "Flush", Some(None)),
        ("declared as a type literal", "lit", "Save", Some(None)),
        ("an outside package's call", "ctx", "Save", Some(None)),
        ("declared as an outside type", "w", "Write", Some(None)),
        ("a standard method its declared type lacks", "c", "String", Some(None)),
        ("a type no project type is named", "q", "Save", Some(None)),
        ("another method its type lacks", "c", "Missing", None),
        ("a receiver nothing declares", "nobody", "Save", None),
    ];
    for (label, receiver, method, want) in rows {
        let r = go_ref(&format!("{receiver}.{method}"), EdgeKind::Calls.into(), RUN_LINE);
        let got = go_typed_receiver_call(receiver, method, &r, &ctx, &go);
        let got = got.as_ref().map(|found| found.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by)));
        assert_eq!(got, want, "{label}");
    }
}
