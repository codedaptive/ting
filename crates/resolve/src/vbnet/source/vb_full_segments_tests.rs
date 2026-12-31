// codechi:test zit
use super::super::vb_test_support::vb;
use super::vb_full_segments;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:677-680: no project, so no root namespace; split at `::` and `.`, lowercased.
#[test]
fn zut_vb_full_segments_splits_the_qualified_name() {
    let ctx = MemoryContext::default();
    let rows: [(&str, &[&str]); 2] = [
        ("Acme.Billing::Invoice::Total", &["acme", "billing", "invoice", "total"]),
        ("Loose", &["loose"]),
    ];
    for (qn, want) in rows {
        let n = vb("n", NodeKind::Method, "Total", qn, "A.vb", 1, 1);
        assert_eq!(vb_full_segments(&n, &ctx), want, "{qn}");
    }
}
