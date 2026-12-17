// codechi:test zit
use super::vb_call_result_type;
use super::vb_receiver_type_tests::fixture;
use crate::vbnet::vb_test_support::reference;

// Fork vbnet-receivers.ts:1154-1177: through a typed name, `Me`, or a type's name; nothing for a receiver-less member
// the type around does not have, or a member the receiver's type lacks.
#[test]
fn zut_vb_call_result_type() {
    let ctx = fixture();
    let r = reference("run", "x", "R.vb", 12);
    for (receiver, member, expected) in [
        (Some("p"), "Make", Some("Widget")),
        (Some("Holder"), "Make", Some("Widget")),
        (Some("Me"), "Field", Some("Holder")),
        (None, "Field", Some("Holder")),
        (None, "Make", None),
        (Some("p"), "Nope", None),
    ] {
        let got = vb_call_result_type(receiver, member, &r, &ctx, 0);
        assert_eq!(got.as_ref().map(|t| t.name.as_str()), expected, "{receiver:?}.{member}");
    }
}
