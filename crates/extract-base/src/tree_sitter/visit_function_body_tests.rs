// codechi:test rit
use super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::*, ExtractorContext,
    ImportHookOutcome, ImportInfo, LanguageHooks,
};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

#[test]
fn an_anonymous_closure_keeps_its_calls_on_the_enclosing_function() {
    let result = run(
        "fn outer() { register(|| { target(); }); }",
        &Config {
            functions: &["function_item", "closure_expression"],
            ..Default::default()
        },
    );
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(
        refs(&result, &named(&result, "outer").id),
        ["register", "target"]
    );
}
#[test]
fn a_struct_declared_in_a_function_is_owned_by_that_function() {
    let result = run(
        "fn outer() { struct Local { x: i32 } }",
        &Config {
            structs: &["struct_item"],
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "Local").qualified_name, "outer::Local");
}

fn function_refs(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn a_forward_defined_callback_argument_is_one_function_ref_owned_by_its_caller() {
    let source = "function run() {\n    register(callback);\n    register(callback);\n}\nfunction callback() {}\n";
    let result = extract_tree_sitter("src/test.ts", source, &CallableFixture::default());
    assert_eq!(
        function_refs(&result, &named(&result, "run").id),
        vec![("callback".to_string(), 2, 13)]
    );
}

#[test]
fn function_ref_gate_keeps_defined_names_and_drops_unknown_names() {
    let source = "function run() {\n    register(callback);\n    register(missing);\n    register(local);\n}\nfunction callback() {}\n";
    let result = extract_tree_sitter("src/test.ts", source, &CallableFixture::default());
    assert_eq!(
        function_refs(&result, &named(&result, "run").id),
        vec![("callback".to_string(), 2, 13)]
    );
}

struct ImportBindings;
impl LanguageHooks for ImportBindings {
    fn extract_import(
        &self,
        node: Node,
        _statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ctx.add_ref("handler".into(), EdgeKind::Imports, node);
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./h".into(),
            signature: "import { handler } from './h';".into(),
            handled_refs: true,
        })
    }
}

#[test]
fn an_imported_binding_passes_the_function_ref_gate_and_an_unimported_name_does_not() {
    let source = "import { handler } from './h';\nfunction run() {\n    register(handler);\n    register(other);\n}\nfunction callback() {}\n";
    let result = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            imports: &["import_statement"],
            hooks: Box::new(ImportBindings),
            ..Default::default()
        },
    );
    assert_eq!(
        function_refs(&result, &named(&result, "run").id),
        vec![("handler".to_string(), 3, 13)]
    );
}

struct ModuleOnlyImport;
impl LanguageHooks for ModuleOnlyImport {
    fn extract_import(
        &self,
        node: Node,
        _statement_source: &WalkSource<'_>,
        ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "./h".into(),
            signature: ctx.walk_source().node_text(node).into(),
            handled_refs: false,
        })
    }
}

#[test]
fn an_import_hook_that_only_names_the_module_still_passes_its_binding_through_the_function_ref_gate(
) {
    let source = "import { handler } from './h';\nfunction run() {\n    register(handler);\n    register(other);\n}\nfunction callback() {}\n";
    let result = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            imports: &["import_statement"],
            hooks: Box::new(ModuleOnlyImport),
            ..Default::default()
        },
    );
    assert_eq!(
        function_refs(&result, &named(&result, "run").id),
        vec![("handler".to_string(), 3, 13)]
    );
}

#[test]
fn a_function_reading_a_file_level_constant_gets_a_references_edge_to_it() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "const TOKEN = 1;\nfunction run() {\n    use(TOKEN);\n}\n",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    let run = named(&result, "run");
    let token = named(&result, "TOKEN");
    assert!(result
        .edges
        .iter()
        .any(|e| e.source == run.id && e.target == token.id && e.kind == EdgeKind::References));
}

#[test]
fn a_local_shadowing_one_constant_prunes_only_that_constant_from_value_reads() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "const TOKEN = 1;\nconst OTHER = 2;\nfunction run() {\n    use(TOKEN);\n    use(OTHER);\n}\nfunction shadow() {\n    const TOKEN = 3;\n}\n",
        &CallableFixture {
            variables: &["lexical_declaration"],
            ..Default::default()
        },
    );
    let run = named(&result, "run");
    let token = named(&result, "TOKEN");
    let other = named(&result, "OTHER");
    assert!(result
        .edges
        .iter()
        .any(|e| e.source == run.id && e.target == other.id && e.kind == EdgeKind::References));
    assert!(!result
        .edges
        .iter()
        .any(|e| e.target == token.id && e.kind == EdgeKind::References));
}

#[test]
fn a_callback_taken_from_a_walked_initializer_is_referenced_once() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "function run() {\n    const h = callback;\n}\nfunction callback() {}\n",
        &CallableFixture::default(),
    );
    assert_eq!(
        function_refs(&result, &named(&result, "run").id),
        vec![("callback".to_string(), 2, 14)]
    );
}

fn calls_from<'a>(result: &'a ExtractionResult, from: &str) -> Vec<&'a str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect()
}

#[test]
fn an_object_method_under_a_method_mapping_is_not_a_node_and_walks_under_its_owner() {
    let source = "function outer() { consume({ go() { target(); } }); }";
    let defaults = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            functions: &["function_declaration"],
            ..Default::default()
        },
    );
    assert_eq!(
        calls_from(&defaults, &named(&defaults, "outer").id),
        ["consume", "target"]
    );
    let mapped = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            functions: &["function_declaration"],
            methods: &["method_definition"],
            ..Default::default()
        },
    );
    assert_eq!(mapped.nodes.len(), 2, "{:?}", mapped.nodes);
    assert!(!mapped.nodes.iter().any(|n| n.name == "go"));
    assert_eq!(
        calls_from(&mapped, &named(&mapped, "outer").id),
        ["consume", "target"]
    );
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "execution/recovery_u3_body_walk.rs"]
mod recovery_u3_body_walk;
#[path = "execution/recovery_u3_body_aggregates.rs"]
mod recovery_u3_body_aggregates;
#[path = "execution/recovery_u3_body_inheritance.rs"]
mod recovery_u3_body_inheritance;
#[path = "execution/recovery_u3_body_impl_scope.rs"]
mod recovery_u3_body_impl_scope;
