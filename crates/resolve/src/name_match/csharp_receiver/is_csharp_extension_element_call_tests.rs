// codechi:test rit
//! A C# extension method calling itself on a lambda's element. Expected values from fork name-matcher.ts:25813-25818.

use crate::name_match::ExactNameMemo;
use super::csharp_fixture::{cs, project};
use super::is_csharp_extension_element_call::is_csharp_extension_element_call;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

const EXT: &str = "static class Ext\n{\n    public static string LiteralValue(this Value v)\n    {\n        return v.Elements.Select(e => e.LiteralValue());\n    }\n    public static string Wrapped(this Value v)\n    {\n        return (x) => x.Wrapped();\n    }\n    public string Plain(Value v)\n    {\n        return v.Elements.Select(e => e.Plain());\n    }\n}\n";

/// Each row: the method calling itself, the receiver, the call's line and column, and whether the receiver is a
/// lambda parameter of an extension method's body before the call.
#[test]
fn zut_is_csharp_extension_element_call() {
    let ctx = project(&[("Ext.cs", EXT)], vec![]);
    let literal = cs(NodeKind::Method, "Ext::LiteralValue", "Ext.cs", 3, 6);
    let wrapped = cs(NodeKind::Method, "Ext::Wrapped", "Ext.cs", 7, 10);
    let plain = cs(NodeKind::Method, "Ext::Plain", "Ext.cs", 11, 14);
    let rows = [
        ("an `e =>` lambda's element", &literal, "e", 5, 40, true),
        ("a `(x) =>` lambda's element", &wrapped, "x", 9, 23, true),
        ("the extension's own parameter", &literal, "v", 5, 40, false),
        ("the lambda stands after the column", &literal, "e", 5, 20, false),
        ("not an extension method", &plain, "e", 13, 40, false),
    ];
    for (label, method, receiver, line, column, expected) in rows {
        let mut r = uref(&method.id, &format!("{receiver}.{}", method.name), EdgeKind::Calls.into(), "Ext.cs", Language::Csharp, line);
        r.column = column;
        assert_eq!(is_csharp_extension_element_call(method, receiver, &r, &ctx, &ExactNameMemo::default()), expected, "{label}");
    }
}
