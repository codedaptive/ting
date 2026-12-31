// codechi:test rit
use super::{
    super::{extract_tree_sitter, test_support::named},
    test_support::Config,
};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
#[test]
fn anonymous_overrides_have_class_scopes_in_both_walkers() {
    for source in [
        "class C { Object value =\nnew pkg.Base<Item>() { public void go() { target(); } }; }",
        "class C { void outer() { Object value =\nnew pkg.Base<Item>() { public void go() { target(); } }; } }",
    ] {
        let result = extract_tree_sitter("test.java", source, &Config {
            language: Language::Java, functions: &[], methods: &["method_declaration"], classes: &["class_declaration"], calls: &["method_invocation"], hooks: Box::new(()), options: Default::default,
        });
        let anon = named(&result, "<Base$anon@2>");
        let method = named(&result, "go");
        assert_eq!(anon.kind, NodeKind::Class);
        assert_eq!(method.kind, NodeKind::Method);
        assert!(method.qualified_name.ends_with("<Base$anon@2>::go"));
        assert!(result.edges.iter().any(|e| e.source == anon.id && e.target == method.id && e.kind == EdgeKind::Contains));
        let extends = result.unresolved_references.iter().find(|r| r.from_node_id == anon.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends)).unwrap();
        assert_eq!((extends.reference_name.as_str(), extends.line, extends.column), ("Base", 1, 4));
        assert!(result.unresolved_references.iter().any(|r| r.from_node_id == method.id && r.reference_name == "target"));
    }
}
