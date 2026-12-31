// codechi:test zut
//! The inner call and the method of a chained call's name.

use super::split_chain_call::split_chain_call;

#[test]
fn a_factory_or_constructor_receiver_and_the_method() {
    assert_eq!(
        split_chain_call("Foo.make().bar"),
        Some(("Foo.make", "bar"))
    );
    assert_eq!(split_chain_call("Foo().bar"), Some(("Foo", "bar")));
    assert_eq!(split_chain_call("a.b().c().d"), Some(("a.b().c", "d")));
}

#[test]
fn a_name_that_is_no_chain() {
    assert_eq!(split_chain_call("foo.bar"), None);
    assert_eq!(split_chain_call("().bar"), None);
    assert_eq!(split_chain_call("Foo().bar.baz"), None);
    assert_eq!(split_chain_call("Foo().ba-r"), None);
    assert_eq!(split_chain_call("Foo()."), None);
}
