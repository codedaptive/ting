// codechi:test rit
use super::objc_hierarchy_at::objc_hierarchy_at;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn objc(id: &str, kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(id, kind, name, qualified, file, Language::Objc, start);
    n.end_line = end;
    n
}

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file("C.h", "@interface C : B\n@end\n");
    c.add_file("B.h", "@interface B : UIView\n@end\n");
    c.add_file(
        "C.m",
        "@implementation C\n- (void)m {\n  [self x];\n}\n@end\n- (void)lost {\n  [self y];\n}\n",
    );
    c.add_node(objc("ch", NodeKind::Class, "C", "C.h", 1, 2));
    c.add_node(objc("bh", NodeKind::Class, "B", "B.h", 1, 2));
    c.add_node(objc("cm", NodeKind::Class, "C", "C.m", 1, 5));
    c.add_node(objc("lost", NodeKind::Method, "D::lost", "C.m", 6, 8));
    c
}

#[test]
fn the_senders_class_then_its_superclasses_system_ones_included() {
    let r = uref("m", "x", EdgeKind::Calls.into(), "C.m", Language::Objc, 3);
    assert_eq!(
        objc_hierarchy_at(&r, &ctx()).unwrap(),
        ["C", "B", "UIView", "UIResponder", "NSObject"]
    );
}

#[test]
fn a_lost_implementation_is_named_by_its_method_and_no_class_is_none() {
    let lost = uref(
        "lost",
        "y",
        EdgeKind::Calls.into(),
        "C.m",
        Language::Objc,
        7,
    );
    assert_eq!(objc_hierarchy_at(&lost, &ctx()).unwrap(), ["D"]);
    let outside = uref("f", "y", EdgeKind::Calls.into(), "Z.m", Language::Objc, 1);
    assert_eq!(objc_hierarchy_at(&outside, &ctx()), None);
}
