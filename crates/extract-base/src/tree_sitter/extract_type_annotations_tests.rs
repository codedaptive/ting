// codechi:test rit
use super::{callable_test_support::CallableFixture, extract_tree_sitter, test_support::named};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn annotation_passes_keep_duplicates_order_ownership_and_absent_metadata() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run<T extends Bound>(input: Input): Output { const local: Local = value; helper(); }",
        &CallableFixture::default(),
    );
    let references = &result.unresolved_references;
    // Pinned f2b04c92 tree-sitter.ts 7637-7653: a body local's annotation is a references edge of the enclosing function.
    assert_eq!(
        references
            .iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["Input", "Output", "Output", "Local", "helper"]
    );
    for reference in &references[..3] {
        assert_eq!(reference.from_node_id, named(&result, "run").id);
        assert_eq!(
            reference.reference_kind,
            ReferenceKind::Edge(EdgeKind::References)
        );
        assert_eq!(
            (
                reference.file_path.as_ref(),
                reference.language,
                reference.candidates.as_ref(),
                reference.row_id
            ),
            (None, None, None, None)
        );
    }
}

#[test]
fn configured_return_field_is_walked_before_the_direct_annotation_pass() {
    let result = extract_tree_sitter(
        "test.ts",
        "function run(input: Input): Output {}",
        &CallableFixture {
            returns: "parameters",
            ..Default::default()
        },
    );
    assert_eq!(
        result
            .unresolved_references
            .iter()
            .map(|r| r.reference_name.as_str())
            .collect::<Vec<_>>(),
        ["Input", "Input", "Output"]
    );
}

#[test]
fn languages_outside_the_pinned_annotation_gate_emit_no_type_references() {
    for language in [
        Language::Javascript,
        Language::Jsx,
        Language::Python,
        Language::Erlang,
        Language::Unknown,
    ] {
        let result = extract_tree_sitter(
            "test.ts",
            "function run(input: Input): Output {}",
            &CallableFixture {
                language,
                ..Default::default()
            },
        );
        assert!(result.unresolved_references.is_empty(), "{language:?}");
    }
}

fn type_refs(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        })
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn a_mapped_property_annotation_references_the_property_it_types() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "class Holder {\n    field: Thing = make();\n}",
        &CallableFixture {
            classes: &["class_declaration"],
            properties: &["public_field_definition"],
            ..Default::default()
        },
    );
    let field = named(&result, "field");
    assert_eq!(field.kind, NodeKind::Property);
    assert_eq!(
        type_refs(&result, &field.id),
        vec![("Thing".to_string(), 2, 11)]
    );
}

#[test]
fn a_type_alias_value_references_its_types_under_the_alias() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "type Alias = Target | Wrapper<Inner>;",
        &CallableFixture {
            aliases: &["type_alias_declaration"],
            ..Default::default()
        },
    );
    let alias = named(&result, "Alias");
    assert_eq!(
        type_refs(&result, &alias.id),
        vec![
            ("Target".to_string(), 1, 13),
            ("Wrapper".to_string(), 1, 22),
            ("Inner".to_string(), 1, 30),
        ]
    );
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "members_types/recovery_u1_type_positions.rs"]
mod recovery_u1_type_positions;
#[path = "members_types/recovery_u1_signature_positions.rs"]
mod recovery_u1_signature_positions;
#[path = "members_types/recovery_u1_alias_members.rs"]
mod recovery_u1_alias_members;
#[cfg(test)]
#[path = "members_types/recovery_u1_mem_alias_paths.rs"]
mod recovery_u1_mem_alias_paths;
