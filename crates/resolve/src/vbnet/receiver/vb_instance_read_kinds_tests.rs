// codechi:test zut
use ::shared::NodeKind;

use super::VB_INSTANCE_READ_KINDS;

#[test]
fn zut_vb_instance_read_kinds() {
    // Fork vbnet-receivers.ts:1420-1421: the value kinds (field, property, constant, variable), then method.
    let expected = [NodeKind::Field, NodeKind::Property, NodeKind::Constant, NodeKind::Variable, NodeKind::Method];
    assert_eq!(VB_INSTANCE_READ_KINDS, expected);
}
