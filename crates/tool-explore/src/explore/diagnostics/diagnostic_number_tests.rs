// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert_eq!(diagnostic_number(1234567.0), "1,234,567");
    assert_eq!(diagnostic_number(-1234.0), "-1,234");
}
