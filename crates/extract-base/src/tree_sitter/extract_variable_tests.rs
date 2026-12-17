// codechi:test rit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, MetadataHooks,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

struct Constants;
impl MetadataHooks for Constants {
    fn is_const(&self, _node: Node) -> bool {
        true
    }
}
#[test]
fn constants_own_initializer_calls_but_body_locals_do_not_mint_symbols() {
    let result = run(
        "const X: i32 = build(); fn f() { let local = work(); }",
        &Config {
            variables: &["const_item", "let_declaration"],
            metadata: Box::new(Constants),
            ..Default::default()
        },
    );
    let constant = named(&result, "X");
    assert_eq!(
        (
            constant.kind,
            constant.is_exported,
            constant.signature.as_deref()
        ),
        (NodeKind::Constant, Some(false), None)
    );
    assert_eq!((constant.start_column, constant.end_column), (6, 7));
    assert_eq!(refs(&result, &constant.id), ["build"]);
    assert_eq!(refs(&result, &named(&result, "f").id), ["work"]);
    assert!(!result.nodes.iter().any(|n| n.name == "local"));
}

fn lexical_fixture() -> CallableFixture {
    CallableFixture {
        variables: &["lexical_declaration"],
        ..Default::default()
    }
}

fn refs_of(result: &ExtractionResult, from: &str, kind: EdgeKind) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn an_initializer_call_is_owned_by_its_declared_variable_with_the_upstream_signature() {
    let result = extract_tree_sitter("src/test.ts", "const cfg = load();", &lexical_fixture());
    let cfg = named(&result, "cfg");
    assert_eq!(cfg.signature.as_deref(), Some("= load()"));
    assert_eq!(
        refs_of(&result, &cfg.id, EdgeKind::Calls),
        vec![("load".to_string(), 1, 12)]
    );
}

#[test]
fn a_long_initializer_signature_is_capped_at_one_hundred_characters_then_ellipsed() {
    let value = format!("load({})", "x".repeat(120));
    let result = extract_tree_sitter(
        "src/test.ts",
        &format!("const cfg = {value};"),
        &lexical_fixture(),
    );
    assert_eq!(
        named(&result, "cfg").signature,
        Some(format!("= {}...", &value[..100]))
    );
}

#[test]
fn a_variable_bound_to_an_arrow_is_a_function_that_owns_its_body_calls() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "const run = () => target();",
        &lexical_fixture(),
    );
    let run = named(&result, "run");
    assert_eq!(run.kind, NodeKind::Function);
    assert_eq!(result.nodes.iter().filter(|n| n.name == "run").count(), 1);
    assert_eq!(
        refs_of(&result, &run.id, EdgeKind::Calls),
        vec![("target".to_string(), 1, 18)]
    );
}

#[test]
fn a_variable_annotation_references_its_type_and_its_initializer_call_stays_owned() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "const cfg: Config = load();",
        &lexical_fixture(),
    );
    let cfg = named(&result, "cfg");
    assert_eq!(
        refs_of(&result, &cfg.id, EdgeKind::References),
        vec![("Config".to_string(), 1, 11)]
    );
    assert_eq!(
        refs_of(&result, &cfg.id, EdgeKind::Calls),
        vec![("load".to_string(), 1, 20)]
    );
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "value_declarations/recovery_u1_variables.rs"]
mod recovery_u1_variables;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_vars_walk_marks.rs"]
mod recovery_u1_vars_walk_marks;
#[cfg(test)]
#[path = "value_declarations/recovery_u1_vars_go_short.rs"]
mod recovery_u1_vars_go_short;
