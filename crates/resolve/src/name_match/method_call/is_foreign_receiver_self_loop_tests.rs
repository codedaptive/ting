// codechi:test rit
//! A by-name guess landing on the caller through another object.

use crate::name_match::ExactNameMemo;
use super::is_foreign_receiver_self_loop::is_foreign_receiver_self_loop;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn another_objects_call_to_the_callers_name_is_no_recursion() {
    let m = node(
        "unbind",
        NodeKind::Method,
        "unbind",
        "W::unbind",
        "A.swift",
        Language::Swift,
        1,
    );
    let r = uref(
        "unbind",
        "wrapped.unbind",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        2,
    );
    let ctx = MemoryContext::default();
    assert!(is_foreign_receiver_self_loop(&m, "wrapped", &r, &ctx, &ExactNameMemo::default()));
    assert!(!is_foreign_receiver_self_loop(&m, "self", &r, &ctx, &ExactNameMemo::default()));
    let other = uref(
        "other",
        "wrapped.unbind",
        EdgeKind::Calls.into(),
        "A.swift",
        Language::Swift,
        2,
    );
    assert!(!is_foreign_receiver_self_loop(&m, "wrapped", &other, &ctx, &ExactNameMemo::default()));
    let go = uref(
        "unbind",
        "w.unbind",
        EdgeKind::Calls.into(),
        "a.go",
        Language::Go,
        2,
    );
    assert!(!is_foreign_receiver_self_loop(&m, "w", &go, &ctx, &ExactNameMemo::default()));
}

/// Fork name-matcher.ts:25802-25805: a C# extension method calling itself on a lambda's element is recursion; on
/// another receiver it is a foreign self-loop. Each row: the receiver of `LiteralValue` on line 5 and the answer.
#[test]
fn a_csharp_extension_calling_itself_on_a_lambdas_element_is_recursion() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Ext.cs", "static class Ext\n{\n    public static string LiteralValue(this Value v)\n    {\n        return w.LiteralValue() + v.Elements.Select(e => e.LiteralValue());\n    }\n}\n");
    let mut m = node("lv", NodeKind::Method, "LiteralValue", "Ext::LiteralValue", "Ext.cs", Language::Csharp, 3);
    m.end_line = 6;
    for (receiver, column, expected) in [("e", 70, false), ("w", 15, true)] {
        let mut r = uref("lv", &format!("{receiver}.LiteralValue"), EdgeKind::Calls.into(), "Ext.cs", Language::Csharp, 5);
        r.column = column;
        assert_eq!(is_foreign_receiver_self_loop(&m, receiver, &r, &ctx, &ExactNameMemo::default()), expected, "{receiver}");
    }
}
