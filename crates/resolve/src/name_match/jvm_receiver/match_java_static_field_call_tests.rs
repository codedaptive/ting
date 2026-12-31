// codechi:test rit
//! Java `Type.FIELD.m()` shapes the `match_reference` integration test leaves out.

use super::match_java_static_field_call::match_java_static_field_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn an_enum_constant_a_nested_type_and_a_library_owner() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("C.java", "class C {\n void run() {\n  X.Y.m();\n }\n}\n");
    for (id, kind, name, qualified, path) in [
        ("c", NodeKind::Class, "C", "p::C", "C.java"),
        ("run", NodeKind::Method, "run", "p::C::run", "C.java"),
        ("op", NodeKind::Enum, "Op", "p::Op", "Op.java"),
        ("plus", NodeKind::EnumMember, "PLUS", "p::Op::PLUS", "Op.java"),
        ("plus-apply", NodeKind::Method, "apply", "p::Op::PLUS::apply", "Op.java"),
        ("op-describe", NodeKind::Method, "describe", "p::Op::describe", "Op.java"),
        ("outer", NodeKind::Class, "Outer", "p::Outer", "O.java"),
        ("inner", NodeKind::Class, "Inner", "p::Outer::Inner", "O.java"),
    ] {
        ctx.add_node(node(id, kind, name, qualified, path, Language::Java, 1));
    }
    let rows: [(&str, &str, Option<Option<&str>>); 6] = [
        ("Op.PLUS", "apply", Some(Some("plus-apply"))),
        ("Op.PLUS", "describe", Some(Some("op-describe"))),
        ("Op.PLUS", "absent", Some(None)),
        ("Op.MISSING", "go", None),
        ("Outer.Inner", "make", None),
        ("Lib.FIELD", "go", Some(None)),
    ];
    for (receiver, method, expected) in rows {
        let r = uref("run", &format!("{receiver}.{method}"), EdgeKind::Calls.into(), "C.java", Language::Java, 3);
        let got = match_java_static_field_call(receiver, method, &r, &ctx, &SwiftMemo::default());
        assert_eq!(got.map(|d| d.map(|m| m.target_node_id)), expected.map(|d| d.map(String::from)), "{receiver}.{method}");
    }
}
