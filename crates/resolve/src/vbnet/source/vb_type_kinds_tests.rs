// codechi:test zut
use ::shared::NodeKind;

use super::VB_TYPE_KINDS;

#[test]
fn zut_vb_type_kinds() {
    assert_eq!(VB_TYPE_KINDS, [NodeKind::Class, NodeKind::Struct, NodeKind::Interface]);
}
