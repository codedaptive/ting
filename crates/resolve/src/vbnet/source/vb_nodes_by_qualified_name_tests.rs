// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_nodes_by_qualified_name;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork vbnet-receivers.ts:442-461: the file's VB.NET nodes by lowercased qualified name, in file order.
#[test]
fn zut_vb_nodes_by_qualified_name_groups_case_aside() {
    let mut ctx = MemoryContext::default();
    for n in [
        vb("foo", NodeKind::Class, "Foo", "Acme::Foo", "A.vb", 1, 5),
        node("cs", NodeKind::Class, "Foo", "Acme::Foo", "A.vb", Language::Csharp, 1),
        vb("bar", NodeKind::Method, "Bar", "Acme::Bar", "A.vb", 6, 7),
        vb("foo2", NodeKind::Method, "FOO", "ACME::FOO", "A.vb", 8, 9),
        vb("elsewhere", NodeKind::Class, "Foo", "Acme::Foo", "B.vb", 1, 5),
    ] {
        ctx.add_node(n);
    }
    let index = vb_nodes_by_qualified_name("A.vb", &ctx);
    let rows: [(&str, &[&str]); 2] = [("acme::foo", &["foo", "foo2"]), ("acme::bar", &["bar"])];
    assert_eq!(index.len(), rows.len());
    for (qn, want) in rows {
        let got: Vec<&str> = index[qn].iter().map(|n| n.id.as_str()).collect();
        assert_eq!(got, want, "{qn}");
    }
}
