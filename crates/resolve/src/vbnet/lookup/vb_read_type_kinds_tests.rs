// codechi:test zut
use ::shared::NodeKind;

use super::VB_READ_TYPE_KINDS;

#[test]
fn zut_vb_read_type_kinds() {
    // Fork vbnet-receivers.ts:1410-1411: the shared-call types (class, struct, interface), then enum.
    let expected = [NodeKind::Class, NodeKind::Struct, NodeKind::Interface, NodeKind::Enum];
    assert_eq!(VB_READ_TYPE_KINDS, expected);
}
