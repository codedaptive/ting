// codechi:test rit
use super::vb_receiver_at_tests::shown;
use super::{vb_member_at, VbReceiver};
use crate::vbnet::vb_test_support::{fixture, reference, vb};
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::NodeKind;

/// The `Win32` fixture with an enum `Win32.ShowWindowCommands`, and namespace `Acme.Billing` declaring `Invoice`.
pub(super) fn nested() -> MemoryContext {
    let mut ctx = fixture();
    ctx.add_file("A.vb", "Namespace Acme.Billing\n    Public Class Invoice\n    End Class\nEnd Namespace\n");
    for n in [
        vb("enum", NodeKind::Enum, "ShowWindowCommands", "Win32::ShowWindowCommands", "Win32.vb", 2, 2),
        vb("show", NodeKind::EnumMember, "Show", "Win32::ShowWindowCommands::Show", "Win32.vb", 2, 2),
        vb("billing", NodeKind::Namespace, "Billing", "Acme.Billing", "A.vb", 1, 4),
        vb("invoice", NodeKind::Class, "Invoice", "Acme.Billing::Invoice", "A.vb", 2, 3),
    ] {
        ctx.add_node(n);
    }
    ctx
}

// Fork vbnet-receivers.ts:1527-1551: through a type's name a nested type, through a value only values; a value member
// holds a value of its type; through a namespace a type it declares or a namespace nested in it.
#[test]
fn zut_vb_member_at() {
    let ctx = nested();
    let r = reference("move", "x.y", "Caller.vb", 3);
    let win32 = ctx.get_node_by_id("win32").into_iter().collect::<Vec<_>>();
    let through_type = VbReceiver { owners: win32.clone(), through_type: true, ..VbReceiver::default() };
    let value = VbReceiver { owners: win32, ..VbReceiver::default() };
    let acme = VbReceiver { namespace: Some(vec!["acme".into()]), ..VbReceiver::default() };
    let billing = VbReceiver { namespace: Some(vec!["acme".into(), "billing".into()]), ..VbReceiver::default() };
    let none: Vec<String> = Vec::new();
    for (case, at, name, expected) in [
        ("nested type", &through_type, "ShowWindowCommands", Some((vec!["enum".to_string()], None, true, false))),
        ("type through a value", &value, "ShowWindowCommands", None),
        ("built-in value", &through_type, "SWP_NOSIZE", Some((none.clone(), Some("UInteger".to_string()), false, false))),
        ("no owners", &VbReceiver::default(), "SWP_NOSIZE", None),
        ("type in namespace", &billing, "Invoice", Some((vec!["invoice".to_string()], None, true, false))),
        ("nested namespace", &acme, "Billing", Some((none.clone(), None, false, false))),
        ("nothing in namespace", &acme, "Nope", None),
    ] {
        let got = vb_member_at(at, name, &r, &ctx);
        if case == "nested namespace" {
            assert_eq!(got.as_ref().and_then(|g| g.namespace.clone()), Some(vec!["acme".into(), "billing".into()]));
        }
        assert_eq!(shown(got), expected, "{case}");
    }
}
