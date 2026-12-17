// codechi:test rit
//! The receiver-name guesses for a C# call. Expected values from fork name-matcher.ts:25106-25542.

use crate::name_match::ExactNameMemo;
use super::csharp_fixture::{cs, project};
use super::csharp_receiver_guesses::csharp_receiver_guesses;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

const USE: &str = "using Db = Lib.Store;\nusing Other = Lib.Other;\nclass Use\n{\n    void Go() { }\n}\n";

/// Each row: the receiver of `Save` on line 5, whether it is a local of a built-in type, and the guess (target,
/// confidence, how).
#[test]
fn zut_csharp_receiver_guesses() {
    let ctx = project(
        &[("Use.cs", USE)],
        vec![
            cs(NodeKind::Class, "Use", "Use.cs", 3, 6),
            cs(NodeKind::Method, "Use::Go", "Use.cs", 5, 5),
            cs(NodeKind::Class, "Lib::Store", "Store.cs", 1, 4),
            cs(NodeKind::Method, "Lib::Store::Save", "Store.cs", 3, 3),
            cs(NodeKind::Class, "Lib::Other", "Other.cs", 1, 2),
        ],
    );
    let target = "Lib::Store::Save";
    let rows = [
        ("strategy 1: the receiver names the class", "Store", false, Some((target, 0.85, ResolvedBy::QualifiedName))),
        ("a using alias names the type", "Db", false, Some((target, 0.9, ResolvedBy::InstanceMethod))),
        ("an aliased type without the method decides alone", "Other", false, None),
        ("an outside type's name stops the guesses", "Console", false, None),
        ("a keyword type stops the guesses", "string", false, None),
        ("strategy 2: named after the class", "store", false, Some((target, 0.8, ResolvedBy::InstanceMethod))),
        ("declared: strategy 2 skipped, strategy 3's lone method", "store", true, Some((target, 0.7, ResolvedBy::InstanceMethod))),
    ];
    for (label, receiver, declared, expected) in rows {
        let r = uref("Use::Go", &format!("{receiver}.Save"), EdgeKind::Calls.into(), "Use.cs", Language::Csharp, 5);
        let got = csharp_receiver_guesses(receiver, "Save", declared, &r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), &JsImportResolver::new());
        let got = got.as_ref().map(|m| (m.target_node_id.as_str(), m.confidence, m.resolved_by));
        assert_eq!(got, expected, "{label}");
    }
}
