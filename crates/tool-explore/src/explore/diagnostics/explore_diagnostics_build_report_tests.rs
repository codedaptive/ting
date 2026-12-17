// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let d = diag();
    let r = d.build_report("😀", 2, 10, 0);
    assert_eq!(r["envelope"]["chars"], 2);
    assert_eq!(r["envelope"]["sourceChars"], 0);
    assert_eq!(r["envelope"]["metaShare"], 1.0);
}
