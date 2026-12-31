// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert_eq!(get_explore_output_budget(500).max_output_chars, 24000);
}
