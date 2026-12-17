// codechi:test rit
//! A Go method value through a variable or a type's name (fork name-matcher.ts:330-347), and the unique-name fallback
//! an untyped receiver no type is named like reaches (:384-392).

use super::go_member_function_ref::go_member_function_ref;
use crate::driver::go::GoMemo;
use crate::name_match::receiver_type::go_receiver_fixture::{go_receiver_project, go_ref, RUN_LINE};
use ::resolve_base::test_support::node;
use ::resolve_base::types::ResolvedBy;
use ::shared::{Language, NodeKind, ReferenceKind};

#[test]
fn zut_go_member_function_ref() {
    let (mut ctx, go) = (go_receiver_project(), GoMemo::default());
    // The project's one `Print`, a method of `Printer`: the fallback's lone candidate.
    ctx.add_node(node("printer_print", NodeKind::Method, "Print", "Printer::Print", "store/store.go", Language::Go, 13));
    // Expected (target, confidence, resolvedBy): `resolveMethodOnType` at 0.9 'function-ref' (fork :330-347), the
    // unique-name fallback at 0.8 'function-ref' (:384-392).
    let by = ResolvedBy::FunctionRef;
    let rows: [(&str, &str, &str, Option<(&str, f64, ResolvedBy)>); 9] = [
        ("declared through a package", "c", "Save", Some(("store_save", 0.9, by))),
        ("an imported function's result", "a", "Save", Some(("store_save", 0.9, by))),
        ("asserted to a project interface", "l", "Save", Some(("saver_save", 0.9, by))),
        ("the one struct named like the receiver", "Store", "Save", Some(("store_save", 0.9, by))),
        ("asserted to an outside type", "f", "Flush", None),
        ("declared as an outside type", "w", "Write", None),
        ("an outside package's call", "ctx", "Done", None),
        ("a lone method whose owner shares the receiver's word", "printer", "Print", Some(("printer_print", 0.8, by))),
        ("a lone method whose owner the receiver is not named after", "out", "Print", None),
    ];
    for (label, receiver, member, want) in rows {
        let r = go_ref(&format!("{receiver}.{member}"), ReferenceKind::FunctionRef, RUN_LINE);
        let got = go_member_function_ref(receiver, member, &r, &ctx, &go);
        let got = got.as_ref().map(|f| (f.target_node_id.as_str(), f.confidence, f.resolved_by));
        assert_eq!(got, want, "{label}");
    }
}
