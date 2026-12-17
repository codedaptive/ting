// codechi:test rit
//! A Java receiver typed as a field of the class around the call or of a class around that.

use super::java_field_type::java_field_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn reads_the_tightest_class_first_then_the_classes_around_it() {
    let mut ctx = MemoryContext::default();
    let mut inner = node("inner", NodeKind::Class, "Inner", "p::Outer::Inner", "F.java", Language::Java, 4);
    inner.end_line = 9;
    ctx.add_node(node("outer", NodeKind::Class, "Outer", "p::Outer", "F.java", Language::Java, 1));
    ctx.add_node(inner);
    for (owner, name, signature, line) in [
        ("p::Outer", "repo", "Repo repo", 2),
        ("p::Outer", "handler", "Handler handler", 3),
        ("p::Outer", "count", "int count", 3),
        ("p::Outer::Inner", "repo", "Local repo", 5),
    ] {
        let mut field = node(name, NodeKind::Field, name, &format!("{owner}::{name}"), "F.java", Language::Java, line);
        field.signature = Some(signature.into());
        ctx.add_node(field);
    }
    let rows: [(&str, Option<&str>); 7] = [
        ("repo", Some("Local")),
        ("this.repo", Some("Local")),
        ("Outer.this.repo", Some("Repo")),
        ("handler", Some("Handler")),
        ("count", None),
        ("Missing.this.repo", None),
        ("a.b", None),
    ];
    for (receiver, expected) in rows {
        let r = uref("m", &format!("{receiver}.go"), EdgeKind::Calls.into(), "F.java", Language::Java, 6);
        assert_eq!(java_field_type(receiver, &r, &ctx).as_deref(), expected, "{receiver}");
    }
}
