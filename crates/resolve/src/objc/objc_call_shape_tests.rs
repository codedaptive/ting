// codechi:test rit
use super::objc_call_shape::objc_call_shape;
use super::objc_shape::ObjcShape;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const M: &str = "x\n[super init];\n[self helper];\n[[self class] make:1];\nblock();\n[obj run];\n[x done]; done();\nfoo.bar();\n";

fn shape(name: &str, line: u32) -> Option<ObjcShape> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.m", M);
    let r = uref(
        "f",
        name,
        EdgeKind::Calls.into(),
        "A.m",
        Language::Objc,
        line,
    );
    objc_call_shape(&r, &ctx)
}

#[test]
fn super_self_and_class_sends() {
    assert_eq!(shape("init", 2), Some(ObjcShape::SuperSend));
    assert_eq!(shape("helper", 3), Some(ObjcShape::SelfSend));
    assert_eq!(shape("make:", 4), Some(ObjcShape::SelfSend));
}

#[test]
fn c_call_syntax_outside_a_message() {
    assert_eq!(shape("block", 5), Some(ObjcShape::CCall));
    // `[x done]` is a message, `done()` after it a C call.
    assert_eq!(shape("done", 7), Some(ObjcShape::CCall));
    // A member after `.` is no bare name.
    assert_eq!(shape("bar", 8), None);
}

#[test]
fn another_receiver_another_language_or_kind_has_no_shape() {
    assert_eq!(shape("run", 6), None);
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.m", M);
    let swift = uref(
        "f",
        "init",
        EdgeKind::Calls.into(),
        "A.m",
        Language::Swift,
        2,
    );
    assert_eq!(objc_call_shape(&swift, &ctx), None);
    let refs = uref(
        "f",
        "init",
        ReferenceKind::Edge(EdgeKind::References),
        "A.m",
        Language::Objc,
        2,
    );
    assert_eq!(objc_call_shape(&refs, &ctx), None);
    assert_eq!(shape("obj.run", 6), None);
}
