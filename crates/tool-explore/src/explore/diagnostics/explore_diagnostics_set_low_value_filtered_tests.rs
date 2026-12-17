// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.set_low_value_filtered(10, 7);
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["selection"]["filesGrouped"], 10);
    assert_eq!(r["selection"]["filesPastLowValueFilter"], 7);
}
