// codechi:test rit
use super::{vb_receiver_type, VbReceiverType};
use crate::vbnet::vb_test_support::{reference, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

/// `Holder` with `Make() As Widget`; `Caller` with a field `Field As Holder` and `Run(p As Holder)` holding locals.
pub(super) fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "R.vb",
        "Public Class Holder\n    Function Make() As Widget\n    End Function\nEnd Class\nPublic Class Widget\nEnd Class\nPublic Class Caller\n    Public Field As Holder\n    Sub Run(p As Holder)\n        Dim made = p.Make()\n        Dim o As Object\n        x = 1\n    End Sub\nEnd Class\n",
    );
    for n in [
        vb("holder", NodeKind::Class, "Holder", "Holder", "R.vb", 1, 4),
        vb("make", NodeKind::Method, "Make", "Holder::Make", "R.vb", 2, 3),
        vb("widget", NodeKind::Class, "Widget", "Widget", "R.vb", 5, 6),
        vb("caller", NodeKind::Class, "Caller", "Caller", "R.vb", 7, 14),
        vb("field", NodeKind::Field, "Field", "Caller::Field", "R.vb", 8, 8),
        vb("run", NodeKind::Method, "Run", "Caller::Run", "R.vb", 9, 13),
    ] {
        ctx.add_node(n);
    }
    ctx
}

// Fork vbnet-receivers.ts:1043-1051, 1185-1200: a parameter's or local's type, a call's result type, a member's type;
// undefined (`Unbound`) when nothing binds the name; null (`Unknown`) past depth 2.
#[test]
fn zut_vb_receiver_type() {
    let ctx = fixture();
    let r = reference("run", "x", "R.vb", 12);
    for (name, depth, expected) in [
        ("p", 0, "Holder"),
        ("made", 0, "Widget"),
        ("o", 0, "Object"),
        ("Field", 0, "Holder"),
        ("Nope", 0, "unbound"),
        ("p", 3, "unknown"),
    ] {
        let got = match vb_receiver_type(name, &r, &ctx, depth) {
            VbReceiverType::Unbound => "unbound".to_string(),
            VbReceiverType::Unknown => "unknown".to_string(),
            VbReceiverType::Typed(t) => t.name,
        };
        assert_eq!(got, expected, "{name} at {depth}");
    }
}
