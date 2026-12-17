// codechi:test rit
use super::ErlangExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn application_resources_ignore_irrelevant_properties_and_nonatom_dependencies() {
    let result = extract_tree_sitter("src/m.APP.SRC", "{application, m, [{description, \"nothing\"}, {env, [{x, ignored}]}, {mod, {boot, []}}, {applications, [kernel, \"skip\"]}] }.", &ErlangExtractor::default());
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_name.as_str(), r.reference_kind))
        .collect();
    assert_eq!(
        refs,
        [
            ("boot", ReferenceKind::Edge(EdgeKind::References)),
            ("kernel", ReferenceKind::Edge(EdgeKind::Imports))
        ]
    );
}
