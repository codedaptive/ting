// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.note_session(None);
    assert!(d.build_report("", 0, 0, 0).get("session").is_none());
}
