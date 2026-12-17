// codechi:test rit
use super::objc_supertypes_of::objc_supertypes_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn class(id: &str, name: &str, file: &str, start: u32, end: u32) -> ::shared::Node {
    let mut n = node(id, NodeKind::Class, name, name, file, Language::Objc, start);
    n.end_line = end;
    n
}

#[test]
fn the_interface_line_names_the_superclass_past_a_macro_line() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.h",
        "#import <F.h>\nNS_SWIFT_NAME(X)\n@interface A : B\n@end\n",
    );
    ctx.add_file("A.m", "@implementation A\n@end\n");
    ctx.add_node(class("1", "A", "A.h", 2, 4));
    ctx.add_node(class("2", "A", "A.m", 1, 2));
    assert_eq!(objc_supertypes_of("A", &ctx), ["B"]);
}

#[test]
fn a_system_class_takes_the_tables_superclass_and_an_unknown_one_none() {
    let ctx = MemoryContext::default();
    assert_eq!(objc_supertypes_of("UIButton", &ctx), ["UIControl"]);
    assert!(objc_supertypes_of("Nothing", &ctx).is_empty());
}
