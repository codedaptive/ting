// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_members_named;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork vbnet-receivers.ts:463-491: a Partial class's parts in two files (no project root: both in no project, which
// counts as one), members by lowercased `<owner>::<name>`.
#[test]
fn zut_vb_members_named_reads_every_partial_part() {
    let mut ctx = MemoryContext::default();
    let owner = vb("shape", NodeKind::Class, "Shape", "Shape", "Shape.vb", 1, 10);
    for n in [
        owner.clone(),
        vb("area", NodeKind::Property, "Area", "Shape::Area", "Shape.vb", 2, 4),
        vb("part", NodeKind::Class, "shape", "SHAPE", "Shape.Draw.vb", 1, 10),
        vb("draw", NodeKind::Method, "draw", "SHAPE::draw", "Shape.Draw.vb", 2, 4),
        vb("other", NodeKind::Class, "Shape", "Other::Shape", "Other.vb", 1, 10),
        vb("other_draw", NodeKind::Method, "Draw", "Other::Shape::Draw", "Other.vb", 2, 4),
        node("cs", NodeKind::Class, "Shape", "Shape", "Shape.cs", Language::Csharp, 1),
        node("cs_draw", NodeKind::Method, "Draw", "Shape::Draw", "Shape.cs", Language::Csharp, 2),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&str, &[&str]); 3] = [("DRAW", &["draw"]), ("area", &["area"]), ("Missing", &[])];
    for (name, want) in rows {
        let got = vb_members_named(&owner, name, &ctx);
        assert_eq!(got.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), want, "{name}");
    }
}
