// codechi:test rit
use super::objc_shape::ObjcShape;
use super::objc_site::ObjcSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn ctx() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.m",
        "@implementation C\n- (void)m {\n  [super m];\n  done();\n}\n@end\n",
    );
    let mut class = node("C", NodeKind::Class, "C", "C", "C.m", Language::Objc, 1);
    class.end_line = 6;
    ctx.add_node(class);
    ctx
}

fn at(name: &str, line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref(
        "m",
        name,
        EdgeKind::Calls.into(),
        "C.m",
        Language::Objc,
        line,
    )
}

#[test]
fn a_send_to_super_reads_the_senders_hierarchy() {
    let ctx = ctx();
    let r = at("m", 3);
    let site = ObjcSite::read(&r, &ctx);
    assert_eq!(site.shape, Some(ObjcShape::SuperSend));
    assert!(site
        .hierarchy
        .as_ref()
        .is_some_and(|h| h.contains(&"C".to_string())));
}

#[test]
fn c_call_syntax_reads_no_hierarchy() {
    let ctx = ctx();
    let r = at("done", 4);
    let site = ObjcSite::read(&r, &ctx);
    assert_eq!(site.shape, Some(ObjcShape::CCall));
    assert!(site.hierarchy.is_none());
}
