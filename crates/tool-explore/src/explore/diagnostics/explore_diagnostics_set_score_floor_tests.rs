// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.set_score_floor(2.5, 4);
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["selection"]["scoreFloor"], 2.5);
    assert_eq!(r["selection"]["filesPastScoreFloor"], 4);
}
