// codechi:test rit
//! The component a receiver constructs: `new`, `createObject`, parenthesized or not.

use super::constructed_component;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

/// The receiver (`object`) of the first member call in `source`.
fn receiver_of(source: &str) -> Option<String> {
    with_first(source, "member_expression", |member, s| {
        constructed_component(member.child_by_field_name("object").unwrap(), &WalkSource::utf8(s))
    })
}

#[test]
fn zut_constructed_component_reads_new_and_create_object_receivers() {
    assert_eq!(receiver_of("new a.b.C().init();").as_deref(), Some("a.b.C"));
    assert_eq!(receiver_of("(new contenscms.core.mixin()).$init();").as_deref(), Some("contenscms.core.mixin"));
    assert_eq!(receiver_of("createObject(\"component\", \"a.b\").init();").as_deref(), Some("a.b"));
    let named = "(createObject(type=\"component\", component=\"x.Y\")).go();";
    assert_eq!(receiver_of(named).as_deref(), Some("x.Y"));
}

#[test]
fn zut_constructed_component_refuses_other_receivers() {
    assert_eq!(receiver_of("svc.init();"), None);
    assert_eq!(receiver_of("getSvc().init();"), None);
    assert_eq!(receiver_of("createObject(\"java\", \"j.K\").init();"), None);
}
