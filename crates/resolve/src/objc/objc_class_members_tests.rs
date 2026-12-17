// codechi:test zut
//! What one file declares of an Objective-C class starts empty.

use super::objc_class_members::ObjcClassMembers;

#[test]
fn zut_a_class_no_file_has_read_declares_nothing() {
    let members = ObjcClassMembers::default();
    assert!(members.ivars.is_empty());
    assert!(members.own_ivars.is_empty());
    assert!(members.properties.is_empty());
    assert!(members.synthesized.is_empty());
}
