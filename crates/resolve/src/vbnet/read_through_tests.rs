// codechi:test zit
use super::vb_test_support::{fixture, reference, vb};
use super::read_through;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1563-1588 chooses the partial owner in the member's file.
#[test]
fn zut_read_through_selects_member_file_owner() {
    let ctx = fixture();
    let first = vb("shape", NodeKind::Class, "Shape", "Shape", "Shape.vb", 1, 2);
    let member_owner = vb(
        "designer",
        NodeKind::Class,
        "Shape",
        "Shape",
        "Shape.Designer.vb",
        1,
        2,
    );
    let member = vb(
        "size",
        NodeKind::Field,
        "Size",
        "Shape::Size",
        "Shape.Designer.vb",
        2,
        2,
    );
    let r = reference("move", "Shape.Size", "Caller.vb", 3);
    let got = read_through(&member, &[first, member_owner], &r, &ctx, 0.9).unwrap();
    assert_eq!(got.target_node_id, "size");
    assert_eq!(got.also_targets.len(), 1);
    assert_eq!(got.also_targets[0].target_node_id, "designer");
    assert_eq!(got.also_targets[0].metadata, None);
}

// Fork vbnet-receivers.ts:1575 disallows a self-edge.
#[test]
fn zut_read_through_rejects_member_equal_to_source() {
    let ctx = fixture();
    let owner = vb("win32", NodeKind::Class, "Win32", "Win32", "Win32.vb", 1, 8);
    let member = vb(
        "field",
        NodeKind::Field,
        "SWP_NOSIZE",
        "Win32::SWP_NOSIZE",
        "Win32.vb",
        2,
        2,
    );
    let r = reference("field", "Win32.SWP_NOSIZE", "Win32.vb", 2);
    assert!(read_through(&member, &[owner], &r, &ctx, 0.9).is_none());
}
