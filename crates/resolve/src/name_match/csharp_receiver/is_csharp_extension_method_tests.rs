// codechi:test rit
//! Whether a C# method is an extension method. Expected values from fork name-matcher.ts:25822-25843.

use super::csharp_fixture::{cs, project};
use super::is_csharp_extension_method::is_csharp_extension_method;
use crate::name_match::ExactNameMemo;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

const EXT: &str = "static class Ext\n{\n    public static string Trim2(this string s) { return s; }\n    [Pure]\n    public static int Size<T>([NotNull] ref this T v) where T : struct { return 0; }\n    public static bool Wide(\n        this IGuardClause g, string x) { return true; }\n    public string Plain(string s) { return s; }\n    public static string Thisy(string thisValue) { return thisValue; }\n}\n";

/// Each row: the method and whether it is an extension method.
#[test]
fn zut_is_csharp_extension_method() {
    let ctx = project(&[("Ext.cs", EXT)], vec![]);
    let rows = [
        ("this on the first parameter", cs(NodeKind::Method, "Ext::Trim2", "Ext.cs", 3, 3), true),
        ("attributes, type parameters and ref this", cs(NodeKind::Method, "Ext::Size", "Ext.cs", 4, 5), true),
        ("a list that wraps", cs(NodeKind::Method, "Ext::Wide", "Ext.cs", 6, 7), true),
        ("no this", cs(NodeKind::Method, "Ext::Plain", "Ext.cs", 8, 8), false),
        ("a parameter named this-something", cs(NodeKind::Method, "Ext::Thisy", "Ext.cs", 9, 9), false),
        ("another language", node("j", NodeKind::Method, "Trim2", "Ext::Trim2", "Ext.cs", Language::Java, 3), false),
    ];
    for (label, method, expected) in rows {
        assert_eq!(is_csharp_extension_method(&method, &ctx, &ExactNameMemo::default()), expected, "{label}");
    }
}
