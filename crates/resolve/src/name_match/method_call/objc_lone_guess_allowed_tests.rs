// codechi:test rit
//! The Objective-C untyped-receiver gate on the one method of a name. Expected values from fork
//! name-matcher.ts:25432-25434.

use super::objc_lone_guess_allowed::objc_lone_guess_allowed;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn reload() -> Node {
    node("m", NodeKind::Method, "reload", "Base::reload", "Base.h", Language::Objc, 2)
}

#[test]
fn zut_the_sender_itself_is_allowed() {
    let ctx = MemoryContext::default();
    assert!(objc_lone_guess_allowed("self", &reload(), &ctx));
    assert!(!objc_lone_guess_allowed("myself", &reload(), &ctx));
}

#[test]
fn zut_a_receiver_named_after_the_owner_is_allowed() {
    let ctx = MemoryContext::default();
    assert!(objc_lone_guess_allowed("baseController", &reload(), &ctx));
    assert!(!objc_lone_guess_allowed("widget", &reload(), &ctx));
}

#[test]
fn zut_a_receiver_whose_class_reaches_the_owner_is_allowed() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Derived.h", "@interface Derived : Base\n@end\n");
    let mut derived = node("d", NodeKind::Class, "Derived", "Derived", "Derived.h", Language::Objc, 1);
    derived.end_line = 2;
    ctx.add_node(derived);
    assert!(objc_lone_guess_allowed("Derived", &reload(), &ctx));
    assert!(!objc_lone_guess_allowed("Widget", &reload(), &ctx));
}
