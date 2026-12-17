// codechi:test rit
//! The type a Java chain of fields ends on.

use super::java_field_chain_type::java_field_chain_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn walks_each_hop_or_stops_at_a_library_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("F.java", "class App {\n void run(Holder h) {\n  h.x.go();\n }\n}\n");
    ctx.add_node(node("app", NodeKind::Class, "App", "p::App", "F.java", Language::Java, 1));
    ctx.add_node(node("run", NodeKind::Method, "run", "p::App::run", "F.java", Language::Java, 2));
    for name in ["Holder", "Inner", "Leaf"] {
        ctx.add_node(node(name, NodeKind::Class, name, &format!("p::{name}"), "H.java", Language::Java, 1));
    }
    for (owner, name, signature) in [("Holder", "state", "Lib state"), ("Holder", "inner", "Inner inner"), ("Inner", "leaf", "Leaf leaf")] {
        let mut field = node(name, NodeKind::Field, name, &format!("p::{owner}::{name}"), "H.java", Language::Java, 2);
        field.signature = Some(signature.into());
        ctx.add_node(field);
    }
    let rows: [(&str, Option<Option<&str>>); 6] = [
        ("h.inner.leaf", Some(Some("Leaf"))),
        ("h.state", Some(None)),
        ("h.state.deeper", Some(None)),
        ("h.missing", None),
        ("nobody.state", None),
        ("h", None),
    ];
    for (receiver, expected) in rows {
        let r = uref("run", &format!("{receiver}.go"), EdgeKind::Calls.into(), "F.java", Language::Java, 3);
        let got = java_field_chain_type(receiver, &r, &ctx);
        assert_eq!(got.as_ref().map(|t| t.as_deref()), expected, "{receiver}");
    }
}
