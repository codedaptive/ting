// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    assert_eq!(diag().finish("", 0, 10, 0)["envelope"]["sourceShare"], 0.0);
}
