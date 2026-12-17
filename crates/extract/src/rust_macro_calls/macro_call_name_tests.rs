// codechi:test zit
//! Tests for `macro_call_name`.

use super::{macro_call_name, CallReceiver};

#[test]
fn names_a_method_by_its_receiver_as_the_kernel_does() {
    let cases = [
        (CallReceiver::Root("x".into()), Some("x.m")),
        (CallReceiver::Root("self".into()), Some("self.m")),
        (CallReceiver::Root("this".into()), Some("m")),
        (
            CallReceiver::Chain {
                text: "self.store().put()".into(),
                links: 2,
            },
            Some("self.store().put().m"),
        ),
        (
            CallReceiver::PathCall("Foo::new".into()),
            Some("Foo::new().m"),
        ),
        (CallReceiver::Other, Some("m")),
        (CallReceiver::Literal, None),
        (CallReceiver::Metavariable, None),
    ];
    for (receiver, expected) in cases {
        assert_eq!(
            macro_call_name(&receiver, "m").as_deref(),
            expected,
            "receiver: {receiver:?}"
        );
    }
}
