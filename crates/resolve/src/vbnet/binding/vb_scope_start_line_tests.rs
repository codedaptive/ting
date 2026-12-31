// codechi:test rit
use super::super::vb_test_support::{reference, vb};
use super::vb_scope_start_line;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:336-349.
#[test]
fn zut_vb_scope_start_line_is_the_member_the_reference_is_in() {
    let mut ctx = MemoryContext::default();
    for n in [
        vb("class", NodeKind::Class, "C", "C", "C.vb", 1, 20),
        vb("run", NodeKind::Method, "Run", "C::Run", "C.vb", 2, 6),
        vb("field", NodeKind::Field, "F", "C::F", "C.vb", 7, 7),
        vb("prop", NodeKind::Property, "P", "C::P", "C.vb", 8, 12),
        vb("getter", NodeKind::Method, "get_P", "C::get_P", "C.vb", 9, 11),
        vb("other", NodeKind::Method, "Other", "D::Other", "D.vb", 1, 30),
    ] {
        ctx.add_node(n);
    }
    // (from, line, 0-based start)
    let rows = [
        ("run", 4, 1),
        // The node the reference is in wins over a later-starting one around the line.
        ("prop", 10, 7),
        ("field", 7, 6),
        // From the class: the latest-starting method or property around the line.
        ("class", 4, 1),
        ("class", 10, 8),
        // A field is not looked for in the file: the line above the reference.
        ("class", 7, 6),
        ("class", 15, 14),
        // A node in another file does not count, nor one that does not span the line.
        ("other", 4, 1),
        ("run", 10, 8),
        ("missing", 15, 14),
    ];
    for (from, line, want) in rows {
        assert_eq!(vb_scope_start_line(&reference(from, "x", "C.vb", line), &ctx), want, "{from} at {line}");
    }
}
