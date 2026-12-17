// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.note_candidate("a", Default::default());
    d.record_dedup("a", 100, &[]);
    assert_eq!(d.build_report("", 0, 0, 0)["dedup"]["savedChars"], 100);
    d.record_dedup("a", 0, &[]);
    assert_eq!(d.build_report("", 0, 0, 0)["dedup"]["savedChars"], 0);
}
