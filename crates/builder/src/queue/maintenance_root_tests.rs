// codechi:test zut
use super::MAINTENANCE_ROOT;

#[test]
fn the_maintenance_root_is_a_fixed_non_empty_name() {
    assert_eq!(MAINTENANCE_ROOT, "(maintenance)");
    assert!(!MAINTENANCE_ROOT.is_empty());
}
