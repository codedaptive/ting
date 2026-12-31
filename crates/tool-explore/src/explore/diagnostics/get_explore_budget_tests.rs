// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert_eq!(get_explore_budget(25000), 5);
}
