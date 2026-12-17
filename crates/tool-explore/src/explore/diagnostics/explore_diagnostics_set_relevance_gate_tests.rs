// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.set_relevance_gate(0.5, 0.03, true, 3);
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["selection"]["graphGateApplied"], true);
    assert_eq!(r["selection"]["filesRanked"], 3);
}
