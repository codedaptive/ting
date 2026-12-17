// codechi:test rit
//! An Objective-C receiver's class as a member of the class around the call (fork `objcMemberReceiverType`,
//! name-matcher.ts:8618-8667).

use super::objc_member_receiver_type::objc_member_receiver_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn add(ctx: &mut MemoryContext, kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(&format!("{file}:{qualified}:{start}"), kind, name, qualified, file, Language::Objc, start);
    n.end_line = end;
    ctx.add_node(n);
}

const BASE_H: &str = "@interface Base : OFObject\n{\n\tOFDictionary *_headers;\n}\n@property (nonatomic) OFArray *cookies;\n@end\n";
const CHILD_H: &str = "#import \"Base.h\"\n@interface Child : Base\n@property (nonatomic) OFArray *trailers;\n@end\n@interface Child (Extras)\n@property (nonatomic) OFString *extra;\n@end\n";
const CHILD_M: &str = "@interface Child ()\n{\n\tOFNumber *_hidden;\n}\n@property (nonatomic) OFData *pending;\n@end\n@implementation Child\n{\n\tOFString *_own;\n}\n@synthesize pending = mPending;\n- (void)m\n{\n\t[x go];\n}\n@end\n";

/// A `Base` with an `@interface` ivar and property, and a `Child` of it whose method at line 14 of `Child.m` sends.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Base.h", BASE_H);
    ctx.add_file("Child.h", CHILD_H);
    ctx.add_file("Child.m", CHILD_M);
    add(&mut ctx, NodeKind::Class, "Base", "Base.h", 1, 6);
    add(&mut ctx, NodeKind::Property, "Base::cookies", "Base.h", 5, 5);
    add(&mut ctx, NodeKind::Class, "Child", "Child.h", 2, 4);
    add(&mut ctx, NodeKind::Property, "Child::trailers", "Child.h", 3, 3);
    add(&mut ctx, NodeKind::Class, "Child", "Child.h", 5, 7);
    add(&mut ctx, NodeKind::Property, "Child::extra", "Child.h", 6, 6);
    add(&mut ctx, NodeKind::Class, "Child", "Child.m", 1, 6);
    add(&mut ctx, NodeKind::Property, "Child::pending", "Child.m", 5, 5);
    add(&mut ctx, NodeKind::Class, "Child", "Child.m", 7, 16);
    add(&mut ctx, NodeKind::Method, "Child::m", "Child.m", 12, 15);
    ctx
}

fn type_of(ctx: &MemoryContext, receiver: &str) -> Option<String> {
    let r = uref("m", &format!("{receiver}.go"), EdgeKind::Calls.into(), "Child.m", Language::Objc, 14);
    objc_member_receiver_type(receiver, &r, ctx)
}

#[test]
fn zut_a_class_name_self_super_or_a_path_is_no_member() {
    let ctx = project();
    for receiver in ["Base", "self", "super", "self.self", "a.b", "self.a.b", "9x", ""] {
        assert_eq!(type_of(&ctx, receiver), None, "{receiver}");
    }
}

#[test]
fn zut_self_dot_a_name_no_objc_property_node_has_is_no_member() {
    // `_headers` is an ivar, not a property: `self._headers` reads no property.
    assert_eq!(type_of(&project(), "self._headers"), None);
}

mod integration {
    use super::*;

    #[test]
    fn zit_an_ivar_of_the_class_or_one_its_superclass_interface_declares() {
        let ctx = project();
        assert_eq!(type_of(&ctx, "_own").as_deref(), Some("OFString"));
        assert_eq!(type_of(&ctx, "_hidden").as_deref(), Some("OFNumber"));
        assert_eq!(type_of(&ctx, "_headers").as_deref(), Some("OFDictionary"));
    }

    #[test]
    fn zit_a_synthesized_ivar_or_an_underscored_own_property() {
        let ctx = project();
        assert_eq!(type_of(&ctx, "mPending").as_deref(), Some("OFData"));
        assert_eq!(type_of(&ctx, "_trailers").as_deref(), Some("OFArray"));
        // A category's property is never synthesized, and a superclass's is not the calling class's to synthesize.
        assert_eq!(type_of(&ctx, "_extra"), None);
        assert_eq!(type_of(&ctx, "_cookies"), None);
    }

    #[test]
    fn zit_a_property_through_self_from_the_class_up() {
        let ctx = project();
        assert_eq!(type_of(&ctx, "self.trailers").as_deref(), Some("OFArray"));
        assert_eq!(type_of(&ctx, "self.cookies").as_deref(), Some("OFArray"));
        assert_eq!(type_of(&ctx, "self.extra").as_deref(), Some("OFString"));
    }

    #[test]
    fn zit_a_bare_property_name_or_an_undeclared_name_is_no_member() {
        let ctx = project();
        assert_eq!(type_of(&ctx, "trailers"), None);
        assert_eq!(type_of(&ctx, "pending"), None);
        assert_eq!(type_of(&ctx, "_missing"), None);
    }

    #[test]
    fn zit_outside_any_class_is_no_member() {
        let mut ctx = project();
        ctx.add_file("free.c", "void f(void) {\n  [_own go];\n}\n");
        let r = uref("f", "_own.go", EdgeKind::Calls.into(), "free.c", Language::Objc, 2);
        assert_eq!(objc_member_receiver_type("_own", &r, &ctx), None);
    }
}
