// codechi:test rit
use super::swift_head_of::swift_head_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn head(src: &str, kind: NodeKind) -> (Vec<String>, bool) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", src);
    let mut n = node("1", kind, "T", "T", "A.swift", Language::Swift, 1);
    n.end_line = src.lines().count() as u32;
    swift_head_of(&n, &ctx)
}

#[test]
fn attributes_generics_comments_and_where_clauses_drop() {
    let src = "@objc(ChartViewBase) open class ChartViewBase<T>: NSUIView, /* x */ ChartDataProvider where T: Equatable {\n}\n";
    assert_eq!(
        head(src, NodeKind::Class),
        (vec!["NSUIView".into(), "ChartDataProvider".into()], false)
    );
}

#[test]
fn an_extension_and_a_qualified_entry() {
    let src = "extension Kit.Tool: Swift.Equatable, Runner // done\n{\n}\n";
    assert_eq!(
        head(src, NodeKind::Class),
        (vec!["Equatable".into(), "Runner".into()], true)
    );
    assert_eq!(head("struct S {}\n", NodeKind::Struct), (vec![], false));
}
