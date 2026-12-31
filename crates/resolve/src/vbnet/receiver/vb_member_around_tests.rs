// codechi:test rit
use super::vb_member_around;
use crate::vbnet::vb_test_support::{reference, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:1026-1041: a value or method of a type around the reference or one it inherits, else of a
// `Module`.
#[test]
fn zut_vb_member_around() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "F.vb",
        "Public Module Globals\n    Public Current As Session\nEnd Module\nPublic Class Base\n    Public Title As String\nEnd Class\nPublic Class Form\n    Inherits Base\n    Sub Run()\n        x = 1\n    End Sub\nEnd Class\n",
    );
    for n in [
        vb("globals", NodeKind::Class, "Globals", "Globals", "F.vb", 1, 3),
        vb("current", NodeKind::Field, "Current", "Globals::Current", "F.vb", 2, 2),
        vb("base", NodeKind::Class, "Base", "Base", "F.vb", 4, 6),
        vb("title", NodeKind::Field, "Title", "Base::Title", "F.vb", 5, 5),
        vb("form", NodeKind::Class, "Form", "Form", "F.vb", 7, 12),
        vb("run", NodeKind::Method, "Run", "Form::Run", "F.vb", 9, 11),
    ] {
        ctx.add_node(n);
    }
    let r = reference("run", "x", "F.vb", 10);
    for (name, expected) in [("Title", Some("title")), ("run", Some("run")), ("Current", Some("current")), ("Nope", None)] {
        let got = vb_member_around(name, &r, &ctx);
        assert_eq!(got.as_ref().map(|f| f.node.id.as_str()), expected, "{name}");
        assert!(got.is_none_or(|f| f.args.is_empty()), "{name}");
    }
}
