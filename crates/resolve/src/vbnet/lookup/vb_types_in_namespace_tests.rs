// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_types_in_namespace;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:911-925: types (an Enum too) declared directly in the namespace, the reading file's first;
// null when two different types are left.
#[test]
fn zut_vb_types_in_namespace_reads_one_namespace() {
    let mut ctx = MemoryContext::default();
    for n in [
        vb("billing_invoice", NodeKind::Class, "Invoice", "Acme::Billing::Invoice", "A.vb", 1, 2),
        vb("acme_invoice", NodeKind::Class, "Invoice", "Acme::Invoice", "A.vb", 3, 4),
        vb("color", NodeKind::Enum, "Color", "Acme::Billing::Color", "A.vb", 5, 6),
        vb("part_b", NodeKind::Class, "Part", "Acme::Billing::Part", "B.vb", 1, 2),
        vb("part_c", NodeKind::Class, "Part", "Acme::Billing::Part", "C.vb", 1, 2),
        vb("dup_nested", NodeKind::Class, "Dup", "Acme::Billing::Dup", "A.vb", 7, 8),
        vb("dup_dotted", NodeKind::Class, "Dup", "Acme.Billing::Dup", "B.vb", 3, 4),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&[&str], &str, &str, Option<&[&str]>); 6] = [
        (&["acme", "billing"], "Invoice", "B.vb", Some(&["billing_invoice"])),
        (&["acme"], "invoice", "B.vb", Some(&["acme_invoice"])),
        (&["acme", "billing"], "Color", "B.vb", Some(&["color"])),
        (&["acme", "billing"], "Part", "C.vb", Some(&["part_c", "part_b"])),
        (&["acme", "billing"], "Dup", "B.vb", None),
        (&["acme"], "Missing", "B.vb", Some(&[])),
    ];
    for (ns, name, file, want) in rows {
        let ns: Vec<String> = ns.iter().map(|s| s.to_string()).collect();
        let got = vb_types_in_namespace(&ns, name, &reference("caller", name, file, 1), &ctx);
        let ids: Option<Vec<&str>> = got.as_ref().map(|o| o.iter().map(|n| n.id.as_str()).collect());
        assert_eq!(ids.as_deref(), want, "{ns:?} {name} {file}");
    }
}
