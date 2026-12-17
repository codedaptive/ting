// codechi:test zut
use super::HOUSEKEEPING_INTERVAL_ENV;

#[test]
fn zut_the_variable_has_the_ccting_name() {
    assert_eq!(HOUSEKEEPING_INTERVAL_ENV, "CCTING_HOUSEKEEPING_INTERVAL_MS");
}
