// codechi:test rit
//! A member scan's starting state (fork name-matcher.ts:8506-8522).

use super::objc_member_scan::ObjcMemberScan;
use super::objc_scan_state::ObjcScanState;

#[test]
fn zut_a_new_scan_reads_no_class_and_holds_nothing() {
    let s = ObjcMemberScan::default();
    assert!(s.tables.is_empty());
    assert_eq!(s.class, None);
    assert!(!s.in_interface);
    assert_eq!(s.category, None);
    assert_eq!(s.state, ObjcScanState::Body);
    assert_eq!((s.open, s.depth), (0, 0));
    assert_eq!(s.property, None);
}
