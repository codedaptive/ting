// codechi:test rit
//! Recovery U2, React components: the pinned HOC and styled-tag recognition (reactComponentHoc, isTypedStyledTemplate),
//! the component node with its inline render body (extractReactComponentNode), the wrapper walk for a non-inline
//! wrapper (walkComponentWrapper, isComponentWrapperCall), and the function-reference capture of a wrapper argument
//! (captureWrapperArgumentRefs). Each case binds the TSX grammar and maps `lexical_declaration`, the TS variable type
//! whose `variable_declarator` children the pinned extractVariable (tree-sitter.ts:3931-3995) iterates.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn tsx() -> Native {
    let mut native = Native::new("tsx", Language::Tsx);
    native.variables = &["lexical_declaration"];
    native
}

fn function_refs_from<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    let mut names: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef && ids.contains(&r.from_node_id.as_str()))
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    names
}

// Expected (tree-sitter.ts:2475-2502, 2549-2563): a memo-wrapped inline arrow is a Component named by its declarator,
// and the render body's call is owned by it.
#[test]
fn recovery_u2_a_memo_wrapped_inline_render_is_a_component_owning_its_calls() {
    let result = extract_checked("src/A.tsx", "const Button = memo(() => { helper(); });", &tsx());
    assert!(kinds_named(&result, "Button").contains(&NodeKind::Component));
    assert!(refs_from(&result, "Button", EdgeKind::Calls).contains(&"helper"));
}

// Expected (tree-sitter.ts:2483-2485): a styled-components tagged template is a Component, with no inline render.
#[test]
fn recovery_u2_a_styled_tagged_template_is_a_component() {
    let result = extract_checked("src/A.tsx", "const Btn = styled.button`color: red;`;", &tsx());
    assert!(kinds_named(&result, "Btn").contains(&NodeKind::Component));
}

// Expected (tree-sitter.ts:2517-2538): `styled.div<Props>` parses as comparisons around the type argument; the
// leftmost `styled` tag against `<` and the template against `>` make it a styled Component.
#[test]
fn recovery_u2_a_typed_styled_template_is_a_component() {
    let result = extract_checked("src/A.tsx", "const Box = styled.div<Props>`color: red;`;", &tsx());
    assert!(kinds_named(&result, "Box").contains(&NodeKind::Component));
}

// Expected (tree-sitter.ts:2488-2501): a memo wrapper over an imported identifier is a Component with no render.
#[test]
fn recovery_u2_a_memo_of_an_imported_component_is_a_component_without_a_render_body() {
    let result = extract_checked("src/A.tsx", "const Imp = memo(Imported);", &tsx());
    assert!(kinds_named(&result, "Imp").contains(&NodeKind::Component));
}

// Expected (tree-sitter.ts:2614-2635, 2670-2679): the wrapped component (`memo`'s first identifier argument) is what
// the component renders, not a function value, so it is excluded; the comparator after it is captured from the
// component. Both are functions of this file, so the flush gate (1180-1260) would keep either one.
#[test]
fn recovery_u2_a_wrapper_argument_identifier_is_captured_as_a_function_reference() {
    let mut native = tsx();
    native.functions = &["function_declaration"];
    let result = extract_checked(
        "src/A.tsx",
        "function Imported() { return null; }\nfunction areEqual() { return true; }\nconst Imp = memo(Imported, areEqual);",
        &native,
    );
    assert_eq!(function_refs_from(&result, "Imp"), ["areEqual"]);
}

// Expected (tree-sitter.ts:2588-2635, 2657-2662): `withTheme(...)` is not a component wrapper call, so it is walked as
// the component's own code and the call in its function argument is owned by the component.
#[test]
fn recovery_u2_a_non_inline_wrapper_is_walked_so_its_nested_calls_are_owned_by_the_component() {
    let result = extract_checked("src/A.tsx", "const W = memo(withTheme(() => { deep(); }));", &tsx());
    assert!(kinds_named(&result, "W").contains(&NodeKind::Component));
    assert!(refs_from(&result, "W", EdgeKind::Calls).contains(&"deep"));
}
