// codechi:test rit
use std::collections::HashSet;

use super::super::vb_test_support::vb;
use super::vb_known_namespaces;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork vbnet-receivers.ts:857-875: every prefix of each VB.NET namespace; no root namespaces without a project.
#[test]
fn zut_vb_known_namespaces_lists_each_prefix() {
    let mut ctx = MemoryContext::default();
    for file in ["A.vb", "B.vb", "C.cs"] {
        ctx.add_file(file, "");
    }
    for n in [
        vb("billing", NodeKind::Namespace, "Billing", "Acme.Billing", "A.vb", 1, 10),
        vb("tools", NodeKind::Namespace, "Tools", "Vendor::Tools", "B.vb", 1, 10),
        vb("zed", NodeKind::Class, "Zed", "Zed", "B.vb", 11, 12),
        node("other", NodeKind::Namespace, "Other", "Other", "C.cs", Language::Csharp, 1),
    ] {
        ctx.add_node(n);
    }
    let want: HashSet<String> =
        ["acme", "acme.billing", "vendor", "vendor.tools"].into_iter().map(String::from).collect();
    assert_eq!(vb_known_namespaces(&ctx), want);
}
