// codechi:test rit
//! Whether a C# receiver is a local of a built-in type. Expected values from fork name-matcher.ts:24833.

use super::csharp_fixture::{cs, project};
use super::is_csharp_built_in_receiver::is_csharp_built_in_receiver;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "class User\n{\n    private string name;\n    public void Run(int count, Logger log)\n    {\n        string s = \"a\";\n        var t = new Text();\n        s.Go(); count.Go(); log.Go(); t.Go(); name.Go();\n    }\n}\n";

/// Each row: the receiver of the call on line 8 and whether its local type is a built-in one.
#[test]
fn zut_is_csharp_built_in_receiver() {
    let ctx = project(
        &[("User.cs", FILE)],
        vec![cs(NodeKind::Class, "User", "User.cs", 1, 10), cs(NodeKind::Method, "User::Run", "User.cs", 4, 9)],
    );
    let rows = [
        ("a string local", "s", true),
        ("an int parameter", "count", true),
        ("a project-typed parameter", "log", false),
        ("a local made with new", "t", false),
        ("a field is no local", "name", false),
    ];
    for (label, receiver, expected) in rows {
        let r = uref("User::Run", &format!("{receiver}.Go"), EdgeKind::Calls.into(), "User.cs", Language::Csharp, 8);
        assert_eq!(is_csharp_built_in_receiver(receiver, &r, &ctx), expected, "{label}");
    }
}
