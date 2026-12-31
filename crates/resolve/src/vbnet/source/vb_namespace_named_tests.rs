// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_namespace_named;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:888-909: nested in the namespaces around the line, innermost first, then through `Imports`.
#[test]
fn zut_vb_namespace_named_looks_around_then_through_imports() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Acme/Billing.vb", "");
    ctx.add_file("Acme/Reports.vb", "");
    ctx.add_file("Shipping.vb", "");
    ctx.add_file("Vendor.vb", "");
    ctx.add_file("App.vb", "Imports Vendor\nPublic Class App\nEnd Class");
    for n in [
        vb("billing", NodeKind::Namespace, "Billing", "Acme.Billing", "Acme/Billing.vb", 1, 20),
        vb("invoice", NodeKind::Class, "Invoice", "Acme.Billing::Invoice", "Acme/Billing.vb", 2, 19),
        vb("reports", NodeKind::Namespace, "Reports", "Acme.Billing.Reports", "Acme/Reports.vb", 1, 5),
        vb("shipping", NodeKind::Namespace, "Shipping", "Acme.Shipping", "Shipping.vb", 1, 5),
        vb("tools", NodeKind::Namespace, "Tools", "Vendor.Tools", "Vendor.vb", 1, 5),
        vb("app", NodeKind::Class, "App", "App", "App.vb", 2, 3),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&str, &str, u32, Option<&[&str]>); 4] = [
        ("REPORTS", "Acme/Billing.vb", 5, Some(&["acme", "billing", "reports"])),
        ("Shipping", "Acme/Billing.vb", 5, Some(&["acme", "shipping"])),
        ("Tools", "App.vb", 2, Some(&["vendor", "tools"])),
        ("Billing", "App.vb", 2, None),
    ];
    for (name, file, line, want) in rows {
        let got = vb_namespace_named(name, &reference("caller", name, file, line), &ctx);
        let want: Option<Vec<String>> = want.map(|w| w.iter().map(|s| s.to_string()).collect());
        assert_eq!(got, want, "{name} {file}");
    }
}
