// codechi:test rit
use super::test_support::{extract, first_of_kind, with_tree};
use super::VbnetExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::{ExtractionResult, NodeKind};
use ::extract_base::tree_sitter::WalkSource;

/// Each reference of `kind` as (owner name, target, line).
fn refs(result: &ExtractionResult, kind: &str) -> Vec<(String, String, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind.as_str() == kind)
        .map(|r| {
            let owner = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or("?", |n| n.name.as_str());
            (owner.to_string(), r.reference_name.clone(), r.line)
        })
        .collect()
}

#[test]
fn zut_pre_parse_appends_a_missing_newline_only() {
    assert_eq!(VbnetExtractor.pre_parse("Class A\nEnd Class", "a.vb"), "Class A\nEnd Class\n");
    assert_eq!(VbnetExtractor.pre_parse("Class A\nEnd Class\n", "a.vb"), "Class A\nEnd Class\n");
}

#[test]
fn zut_the_package_is_the_namespace_name() {
    let source = "Namespace Acme.Billing\nEnd Namespace\n";
    with_tree(source, |root| {
        let namespace = first_of_kind(root, "namespace_declaration");
        assert_eq!(VbnetExtractor.extract_package(namespace, &WalkSource::utf8(source)).as_deref(), Some("Acme.Billing"));
    });
}

#[test]
fn zut_a_declaration_is_its_own_body() {
    let source = "Class A\nEnd Class\n";
    with_tree(source, |root| {
        let class = first_of_kind(root, "class_declaration");
        assert_eq!(VbnetExtractor.resolve_body(class, "body").map(|b| b.id()), Some(class.id()));
    });
}

#[test]
fn zut_calls_of_every_shape_are_the_methods() {
    let source = "Class A\n    Sub Run()\n        Validate()\n        _lines.Add(x)\n        Me.Refresh()\n        Convert(Of Integer)(x)\n    End Sub\nEnd Class\n";
    let calls = refs(&extract(source), "calls");
    let expected = [("Run", "Validate", 3), ("Run", "_lines.Add", 4), ("Run", "Refresh", 5), ("Run", "Convert", 6)];
    assert_eq!(calls, expected.map(|(o, t, l)| (o.to_string(), t.to_string(), l)));
}

#[test]
fn zut_member_reads_are_references_of_the_method() {
    let source = "Class A\n    Sub Run()\n        Dim id = AppSession.SessionId\n        x.Reset()\n    End Sub\nEnd Class\n";
    let reads = refs(&extract(source), "references");
    assert_eq!(reads, [("Run".to_string(), "AppSession.SessionId".to_string(), 3)]);
}

#[test]
fn zut_imports_become_import_nodes_named_by_module() {
    let result = extract("Imports System.Collections.Generic\n");
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["System.Collections.Generic"]);
}
