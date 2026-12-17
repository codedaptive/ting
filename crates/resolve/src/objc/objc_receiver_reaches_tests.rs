// codechi:test rit
//! An Objective-C receiver's type reaching a method's owner. Expected values from fork name-matcher.ts:8431-8462.

use super::objc_receiver_reaches::objc_receiver_reaches;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn class(ctx: &mut MemoryContext, name: &str, superclass: Option<&str>) {
    let file = format!("{name}.h");
    let head = superclass.map_or(format!("@interface {name}"), |s| format!("@interface {name} : {s}"));
    ctx.add_file(&file, &format!("{head}\n@end\n"));
    let mut n = node(name, NodeKind::Class, name, name, &file, Language::Objc, 1);
    n.end_line = 2;
    ctx.add_node(n);
}

fn property(ctx: &mut MemoryContext, ty: &str) {
    ctx.add_file("Client.h", &format!("@interface Client\n@property (nonatomic, strong) {ty} *thing;\n@end\n"));
    ctx.add_node(node("thing", NodeKind::Property, "thing", "Client::thing", "Client.h", Language::Objc, 2));
}

fn method(qualified: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap();
    node("m", NodeKind::Method, name, qualified, "Base.h", Language::Objc, 1)
}

fn hierarchy() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "Base", None);
    class(&mut ctx, "Derived", Some("Base"));
    ctx
}

#[test]
fn zut_a_class_receiver_reaches_its_superclass_owner() {
    let ctx = hierarchy();
    assert!(objc_receiver_reaches("Derived", &method("Base::reload"), &ctx));
    assert!(!objc_receiver_reaches("Derived", &method("Other::reload"), &ctx));
}

#[test]
fn zut_a_capitalized_receiver_that_is_no_project_class_reaches_nothing() {
    let mut ctx = hierarchy();
    ctx.add_node(node("p", NodeKind::Property, "Widget", "Client::Widget", "Client.h", Language::Objc, 2));
    assert!(!objc_receiver_reaches("Widget", &method("Widget::reload"), &ctx));
    assert!(objc_receiver_reaches("Base", &method("Base::reload"), &ctx));
}

#[test]
fn zut_a_dotted_receiver_reaches_through_its_property_type() {
    let mut ctx = hierarchy();
    property(&mut ctx, "Derived");
    assert!(objc_receiver_reaches("self.thing", &method("Base::reload"), &ctx));
    assert!(objc_receiver_reaches("self.thing", &method("Derived::reload"), &ctx));
}

#[test]
fn zut_a_dotted_receiver_of_an_unrelated_property_type_reaches_nothing() {
    let mut ctx = hierarchy();
    property(&mut ctx, "Other");
    assert!(!objc_receiver_reaches("self.thing", &method("Base::reload"), &ctx));
}

#[test]
fn zut_an_undotted_lowercase_receiver_is_not_read_as_a_property() {
    let mut ctx = hierarchy();
    property(&mut ctx, "Derived");
    assert!(!objc_receiver_reaches("thing", &method("Base::reload"), &ctx));
}

#[test]
fn zut_a_method_without_an_owner_reaches_nothing() {
    let ctx = hierarchy();
    assert!(!objc_receiver_reaches("Derived", &method("reload"), &ctx));
}

#[test]
fn zut_a_class_cycle_ends_the_walk() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "Ping", Some("Pong"));
    class(&mut ctx, "Pong", Some("Ping"));
    assert!(!objc_receiver_reaches("Ping", &method("Base::reload"), &ctx));
    assert!(objc_receiver_reaches("Ping", &method("Pong::reload"), &ctx));
}

#[test]
fn zut_the_walk_visits_at_most_forty_classes() {
    // C0 : C1 : … : C40. C39 is the fortieth class seen; C40 would be the forty-first.
    let mut ctx = MemoryContext::default();
    for i in 0..=40 {
        let superclass = (i < 40).then(|| format!("C{}", i + 1));
        class(&mut ctx, &format!("C{i}"), superclass.as_deref());
    }
    assert!(objc_receiver_reaches("C0", &method("C39::reload"), &ctx));
    assert!(!objc_receiver_reaches("C0", &method("C40::reload"), &ctx));
}
