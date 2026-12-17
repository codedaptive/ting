// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_namespace_around;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:877-886: the `Namespace` block of the outermost type around the line.
#[test]
fn zut_vb_namespace_around_reads_the_outer_type() {
    let mut ctx = MemoryContext::default();
    for n in [
        vb("ns", NodeKind::Namespace, "Billing", "Acme.Billing", "A.vb", 1, 10),
        vb("invoice", NodeKind::Class, "Invoice", "Acme.Billing::Invoice", "A.vb", 2, 9),
        vb("line", NodeKind::Class, "Line", "Acme.Billing::Invoice::Line", "A.vb", 3, 5),
        vb("loose", NodeKind::Class, "Loose", "Loose", "A.vb", 12, 14),
        vb("x", NodeKind::Class, "X", "Fake::X", "A.vb", 16, 18),
    ] {
        ctx.add_node(n);
    }
    let rows: [(u32, &[&str]); 4] =
        [(4, &["acme", "billing"]), (13, &[]), (17, &[]), (30, &[])];
    for (line, want) in rows {
        assert_eq!(vb_namespace_around("A.vb", line, &ctx), want, "line {line}");
    }
}
