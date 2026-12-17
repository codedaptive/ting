// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.note_candidate("a", Default::default());
    d.note_candidate("b", Default::default());
    d.set_allocation(&[("a".into(), 100)], &["b".into()], 4.0, 200);
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["allocation"]["reserved"], 100);
    assert_eq!(r["files"][1]["allowance"], 0);
}
