// codechi:test zit
//! Tests for `extend_receiver`.

use super::{extend_receiver, CallReceiver};

fn chain(text: &str, links: usize) -> CallReceiver {
    CallReceiver::Chain {
        text: text.to_string(),
        links,
    }
}

#[test]
fn a_name_or_self_grows_a_chain_of_fields_indexes_and_calls() {
    let receiver = extend_receiver(CallReceiver::Root("x".into()), "a", false);
    assert_eq!(receiver, chain("x.a", 1));
    let receiver = extend_receiver(receiver, "b", true);
    assert_eq!(receiver, chain("x.a.b()", 2));
    assert_eq!(extend_receiver(receiver, "0", false), chain("x.a.b().0", 3));
    assert_eq!(
        extend_receiver(CallReceiver::Root("self".into()), "store", true),
        chain("self.store()", 1)
    );
}

#[test]
fn a_chain_keeps_at_most_sixteen_links() {
    let mut receiver = CallReceiver::Root("x".into());
    for _ in 0..16 {
        receiver = extend_receiver(receiver, "f", false);
    }
    assert_eq!(receiver, chain("x.f.f.f.f.f.f.f.f.f.f.f.f.f.f.f.f", 16));
    assert_eq!(extend_receiver(receiver, "f", false), CallReceiver::Other);
}

#[test]
fn links_the_kernel_cannot_write_end_the_chain() {
    assert_eq!(
        extend_receiver(CallReceiver::Root("x".into()), "0", true),
        CallReceiver::Other
    );
    assert_eq!(
        extend_receiver(CallReceiver::Root("é".into()), "a", false),
        CallReceiver::Other
    );
    assert_eq!(
        extend_receiver(CallReceiver::Root("r#type".into()), "a", false),
        CallReceiver::Other
    );
    assert_eq!(
        extend_receiver(chain("x.a", 1), "é", false),
        CallReceiver::Other
    );
}

#[test]
fn other_receivers_become_other_and_a_metavariable_stays_one() {
    for receiver in [
        CallReceiver::PathCall("Foo::new".into()),
        CallReceiver::Literal,
        CallReceiver::Other,
    ] {
        assert_eq!(extend_receiver(receiver, "a", true), CallReceiver::Other);
    }
    assert_eq!(
        extend_receiver(CallReceiver::Metavariable, "a", true),
        CallReceiver::Metavariable
    );
}
