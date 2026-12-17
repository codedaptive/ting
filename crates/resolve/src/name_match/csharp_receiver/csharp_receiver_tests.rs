// codechi:test rit
//! The C# receiver step's routing. Expected values from fork name-matcher.ts:24374-25546.

use crate::name_match::ExactNameMemo;
use super::csharp_fixture::{cs, project};
use super::csharp_receiver::csharp_receiver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const USE: &str = "class Use\n{\n    private string name;\n    void Go()\n    {\n        Store st = new Store();\n        string s = \"a\";\n        st.Save(); s.Save(); name.Save(); Guard.Against.NullOrWhiteSpace(s);\n    }\n}\n";

const EXT: &str = "static class GuardExt\n{\n    public static string NullOrWhiteSpace(this IGuardClause g, string x) { return x; }\n}\n";

/// Each row: the reference on line 8 and the answer (target, confidence, how).
#[test]
fn zut_csharp_receiver() {
    let ctx = project(
        &[("Use.cs", USE), ("GuardExt.cs", EXT)],
        vec![
            cs(NodeKind::Class, "Use", "Use.cs", 1, 10),
            cs(NodeKind::Method, "Use::Go", "Use.cs", 4, 9),
            cs(NodeKind::Class, "Lib::Store", "Store.cs", 1, 4),
            cs(NodeKind::Method, "Lib::Store::Save", "Store.cs", 3, 3),
            cs(NodeKind::Class, "GuardExt", "GuardExt.cs", 1, 4),
            cs(NodeKind::Method, "GuardExt::NullOrWhiteSpace", "GuardExt.cs", 3, 3),
        ],
    );
    let save = "Lib::Store::Save";
    let rows = [
        ("a typed local", "st.Save", Some((save, 0.9, ResolvedBy::InstanceMethod))),
        ("a chained receiver: the lone method of the name", "Guard.Against.NullOrWhiteSpace", Some(("GuardExt::NullOrWhiteSpace", 0.7, ResolvedBy::InstanceMethod))),
        ("a built-in local reaches no instance method", "s.Save", None),
        ("a built-in field decides no target", "name.Save", None),
        ("a class call goes to the guesses", "Store::Save", Some((save, 0.85, ResolvedBy::QualifiedName))),
        ("a name split_method_ref does not split", "make().Save", None),
    ];
    for (label, name, expected) in rows {
        let r = uref("Use::Go", name, EdgeKind::Calls.into(), "Use.cs", Language::Csharp, 8);
        let got = csharp_receiver(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), &JsImportResolver::new());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by));
        assert_eq!(got, expected, "{label}");
    }
}
