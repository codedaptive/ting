// codechi:test zit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.note_candidate("a", Default::default());
    d.record_skip("a", "max-files");
    d.record_render("a", "backref", 0, false);
    let r = d.build_report("", 0, 0, 0);
    assert_eq!(r["files"][0]["render"], "backref");
    assert!(r["files"][0]["skipped"].is_null());
}
