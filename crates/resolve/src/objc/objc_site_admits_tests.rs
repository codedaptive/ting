// codechi:test rit
use super::objc_site::ObjcSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn objc(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    let mut n = node(
        qualified,
        kind,
        name,
        qualified,
        file,
        Language::Objc,
        start,
    );
    n.end_line = end;
    n
}

#[test]
fn each_shape_admits_what_it_can_mean() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "C.m",
        "@implementation C\n- (void)m {\n  [super m];\n  [self n];\n  done();\n}\n@end\n",
    );
    ctx.add_node(objc(NodeKind::Class, "C", "C.m", 1, 7));
    let at = |name: &str, line| {
        uref(
            "m",
            name,
            EdgeKind::Calls.into(),
            "C.m",
            Language::Objc,
            line,
        )
    };
    let own_m = objc(NodeKind::Method, "C::m", "C.m", 2, 6);
    let own_n = objc(NodeKind::Method, "C::n", "C.m", 8, 9);
    let other_n = objc(NodeKind::Method, "D::n", "D.m", 1, 2);
    let block = objc(NodeKind::Property, "T::done", "T.h", 1, 1);
    let func = objc(NodeKind::Function, "done", "F.m", 1, 1);
    let r = at("m", 3);
    assert!(!ObjcSite::read(&r, &ctx).admits(&own_m));
    let r = at("n", 4);
    let site = ObjcSite::read(&r, &ctx);
    assert!(site.admits(&own_n));
    assert!(!site.admits(&other_n));
    let r = at("done", 5);
    let site = ObjcSite::read(&r, &ctx);
    assert!(!site.admits(&block));
    assert!(site.admits(&func));
}

#[test]
fn any_site_drops_another_source_files_global() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "G",
        EdgeKind::References.into(),
        "a.m",
        Language::Objc,
        1,
    );
    let site = ObjcSite::read(&r, &ctx);
    assert!(!site.admits(&objc(NodeKind::Variable, "G", "b.m", 1, 1)));
    assert!(site.admits(&objc(NodeKind::Variable, "G", "b.h", 1, 1)));
}
