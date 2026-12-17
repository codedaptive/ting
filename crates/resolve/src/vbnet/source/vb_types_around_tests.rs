// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_types_around;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

// Fork vbnet-receivers.ts:420-435: VB.NET class, structure and interface nodes around the line, innermost first.
#[test]
fn zut_vb_types_around_lists_innermost_first() {
    let mut ctx = MemoryContext::default();
    let mut other = node("cs", NodeKind::Class, "Outer", "Outer", "A.vb", Language::Csharp, 1);
    other.end_line = 20;
    for n in [
        vb("outer", NodeKind::Class, "Outer", "Outer", "A.vb", 1, 20),
        vb("inner", NodeKind::Class, "Inner", "Outer::Inner", "A.vb", 5, 10),
        vb("run", NodeKind::Method, "Run", "Outer::Inner::Run", "A.vb", 6, 8),
        vb("shape", NodeKind::Struct, "Shape", "Outer::Shape", "A.vb", 12, 15),
        vb("ishape", NodeKind::Interface, "IShape", "Outer::IShape", "A.vb", 12, 13),
        other,
    ] {
        ctx.add_node(n);
    }
    let rows: [(u32, &[&str]); 4] = [
        (7, &["inner", "outer"]),
        (13, &["shape", "ishape", "outer"]),
        (20, &["outer"]),
        (21, &[]),
    ];
    for (line, want) in rows {
        let got: Vec<Node> = vb_types_around("A.vb", line, &ctx);
        assert_eq!(got.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), want, "line {line}");
    }
}
