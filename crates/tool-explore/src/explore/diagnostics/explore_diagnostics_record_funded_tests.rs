// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.note_candidate("a", Default::default());
    d.record_funded("a", 90);
    assert_eq!(d.build_report("", 0, 0, 0)["files"][0]["funded"], 90);
}
