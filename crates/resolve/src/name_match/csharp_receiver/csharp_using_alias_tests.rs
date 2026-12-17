// codechi:test rit
//! A C# file's `using` aliases. Expected values from fork name-matcher.ts:6932-6949.

use crate::name_match::ExactNameMemo;
use super::csharp_using_alias::csharp_using_alias;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

const FILE: &str = "using System;\nusing Assert = Newtonsoft.Json.Tests.XUnitAssert;\n  global using Map = global::System.Collections.Generic.Dictionary<string, int>;\nusing Log = Old.Logger;\nusing Log = New.Logging.Writer;\n";

/// Each row: the receiver and the simple name of the type it aliases.
#[test]
fn zut_csharp_using_alias() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("T.cs", FILE);
    let r = uref("t", "x.y", EdgeKind::Calls.into(), "T.cs", Language::Csharp, 6);
    let rows = [
        ("a namespaced alias", "Assert", Some("XUnitAssert")),
        ("global, global:: and type arguments", "Map", Some("Dictionary")),
        ("the last line written wins", "Log", Some("Writer")),
        ("a plain using names no alias", "System", None),
        ("no alias of the name", "Other", None),
        ("not one identifier", "Assert.That", None),
    ];
    for (label, name, expected) in rows {
        assert_eq!(csharp_using_alias(name, &r, &ctx, &ExactNameMemo::default()).as_deref(), expected, "{label}");
    }
    let gone = uref("t", "x.y", EdgeKind::Calls.into(), "Gone.cs", Language::Csharp, 1);
    assert_eq!(csharp_using_alias("Assert", &gone, &ctx, &ExactNameMemo::default()), None, "an unreadable file");
}
