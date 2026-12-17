// codechi:test zut
use ::shared::NodeKind;

use super::VB_VALUE_KINDS;

#[test]
fn zut_vb_value_kinds() {
    assert_eq!(
        VB_VALUE_KINDS,
        [NodeKind::Field, NodeKind::Property, NodeKind::Constant, NodeKind::Variable]
    );
}
