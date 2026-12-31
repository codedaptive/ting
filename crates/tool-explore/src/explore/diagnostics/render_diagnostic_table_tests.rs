// codechi:test rit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    let text = render_diagnostic_table(&diag().build_report("", 0, 13000, 0));
    assert!(text.contains("13,000 budget"));
    assert!(text.contains("no file source in the final output"));
}
