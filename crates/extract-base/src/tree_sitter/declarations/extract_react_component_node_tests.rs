// codechi:test rit
//! `extract_react_component_node`: the component node of a wrapper-declared React component and the code it owns
//! (f2b04c92 tree-sitter.ts:2549-2680). Each fixture binds the TSX grammar, maps `lexical_declaration` as the variable
//! type whose declarators reach the component rung, and parses cleanly.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn tsx(source: &str, functions: &'static [&'static str]) -> ExtractionResult {
    let mut native = Native::new("tsx", Language::Tsx);
    native.variables = &["lexical_declaration"];
    native.functions = functions;
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter("src/A.tsx", source, &native)
}

fn refs(result: &ExtractionResult, owner: Option<&str>, kind: ReferenceKind) -> Vec<String> {
    let ids: Vec<&str> =
        result.nodes.iter().filter(|n| owner.is_none_or(|o| n.name == o)).map(|n| n.id.as_str()).collect();
    let mut names: Vec<String> = result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == kind)
        .map(|r| r.reference_name.clone())
        .collect();
    names.sort();
    names
}

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

// tree-sitter.ts:2555: the component is named by the declarator and spans it, from its name to the wrapper's end.
#[test]
fn the_component_is_named_by_and_spans_its_declarator() {
    let result = tsx("const Button = memo(() => { helper(); });", &[]);
    let span = result
        .nodes
        .iter()
        .find(|n| n.name == "Button")
        .map(|n| (n.kind, n.start_line, n.start_column, n.end_line, n.end_column));
    assert_eq!(span, Some((NodeKind::Component, 1, 6, 1, 40)));
}

// tree-sitter.ts:2557-2563: an inline render's body is walked under the component, so its calls are the component's.
#[test]
fn an_inline_render_body_is_the_components_code() {
    let result = tsx("const Button = memo(() => { helper(); });", &[]);
    assert_eq!(
        (refs(&result, Some("Button"), CALLS), refs(&result, Some("A.tsx"), CALLS)),
        (vec!["helper".to_string()], vec![])
    );
}

// tree-sitter.ts:2561: the render's parameter defaults run as the component's code.
#[test]
fn an_inline_render_parameter_default_is_the_components_code() {
    let result = tsx("const Button = memo((size = pick()) => null);", &[]);
    assert_eq!(refs(&result, Some("Button"), CALLS), ["pick"]);
}

// tree-sitter.ts:2564-2566, 2588-2600, 2626-2631: without a render the wrapper is walked: a template interpolation is
// the component's, and the `styled.h1` chain names no call.
#[test]
fn a_styled_template_interpolation_is_the_components_and_the_chain_is_no_call() {
    let result = tsx("const Title = styled.h1`color: ${pick()};`;", &[]);
    assert_eq!(
        (refs(&result, Some("Title"), CALLS), refs(&result, None, CALLS)),
        (vec!["pick".to_string()], vec!["pick".to_string()])
    );
}

// tree-sitter.ts:2601-2620: an `.attrs()` function argument is the component's code; the `.attrs` call is not
// recorded.
#[test]
fn an_attrs_function_is_the_components_and_the_attrs_call_is_no_call() {
    let result = tsx("const In = styled.input.attrs(() => ({ value: init() }))`x`;", &[]);
    assert_eq!(
        (refs(&result, Some("In"), CALLS), refs(&result, None, CALLS)),
        (vec!["init".to_string()], vec!["init".to_string()])
    );
}

// tree-sitter.ts:2610-2612, 2657-2662: a wrapper call as a root wrapper's first argument is walked as a wrapper, so
// its render is the component's and `forwardRef` names no call.
#[test]
fn a_nested_wrapper_call_is_walked_as_a_wrapper() {
    let result = tsx("const W = memo(forwardRef((p, r) => { inner(); }));", &[]);
    assert_eq!(
        (refs(&result, Some("W"), CALLS), refs(&result, None, CALLS)),
        (vec!["inner".to_string()], vec!["inner".to_string()])
    );
}

// tree-sitter.ts:2606-2609, 2670-2679: the wrapped component is what the component renders, never a function value;
// a comparator after it is a function reference from the component.
#[test]
fn the_wrapped_component_is_no_function_reference_but_a_comparator_is() {
    let source = "function Imported() { return null; }\nfunction areEqual() { return true; }\nconst Imp = memo(Imported, areEqual);";
    let result = tsx(source, &["function_declaration"]);
    assert_eq!(refs(&result, Some("Imp"), ReferenceKind::FunctionRef), ["areEqual"]);
}
