// codechi:test rit
//! Recovery U2, method sweep: the arms of the pinned walkComponentWrapper (f2b04c92 tree-sitter.ts:2588-2654) that
//! recovery_u2_react.rs does not assert. The wrapper's own chain (`styled`, `.div`, `.attrs`, `memo`, `forwardRef`)
//! records no call, the component it wraps is no function value, and the template, the chain's arguments and a
//! style function are walked as the component's own code. Each case binds TSX and maps `lexical_declaration`.

use super::native_fixture::Native;
use super::observe::{extract_checked, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn tsx() -> Native {
    let mut native = Native::new("tsx", Language::Tsx);
    native.variables = &["lexical_declaration"];
    native.functions = &["function_declaration"];
    native
}

/// The calls the component `B` records, sorted.
fn calls_of_b(source: &str) -> Vec<String> {
    let result = extract_checked("src/A.tsx", source, &tsx());
    refs_from(&result, "B", EdgeKind::Calls).into_iter().map(String::from).collect()
}

fn function_refs_of_b(source: &str) -> Vec<String> {
    let result = extract_checked("src/A.tsx", source, &tsx());
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == "B").map(|n| n.id.as_str()).collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef && ids.contains(&r.from_node_id.as_str()))
        .map(|r| r.reference_name.clone())
        .collect()
}

// Guard (tree-sitter.ts:2590-2600): a typed styled template parses as comparisons; the tag on the left is walked as
// the chain and the template on the right as the component's code, so only the interpolation's call is recorded.
#[test]
fn guard_recovery_u2_a_typed_styled_template_records_only_its_interpolation_call() {
    assert_eq!(calls_of_b("const B = styled.div<Props>`color: ${pick()};`;"), ["pick"]);
}

// Guard (tree-sitter.ts:2601-2610, 2637-2642): a tagged template's argument is its template, walked as the
// component's code, while the `styled(Base)` tag records no call.
#[test]
fn guard_recovery_u2_a_styled_base_template_records_only_its_interpolation_call() {
    let source = "function Base() { return null; }\nconst B = styled(Base)`color: ${pick()};`;";
    assert_eq!(calls_of_b(source), ["pick"]);
}

// Guard (tree-sitter.ts:2614-2616, 2633, 2670-2679): the component `styled(Base)` wraps is what it renders, so it is
// no function reference of the component even when the file defines it.
#[test]
fn guard_recovery_u2_the_component_styled_wraps_is_not_a_function_reference() {
    let source = "function Base() { return null; }\nconst B = styled(Base)`color: ${pick()};`;";
    assert!(function_refs_of_b(source).is_empty());
}

// Guard (tree-sitter.ts:2618-2620, 2657-2662): a component wrapper as `memo`'s first argument is walked as part of
// the wrapper chain, so neither `memo` nor `forwardRef` is a call of the component.
#[test]
fn guard_recovery_u2_a_nested_component_wrapper_records_no_call() {
    let source = "function Inner() { return null; }\nconst B = memo(forwardRef(Inner));";
    assert!(calls_of_b(source).is_empty());
}

// Guard (tree-sitter.ts:2618-2620, 2614-2616, 2670-2679): the component the nested wrapper wraps is excluded there,
// and the outer argument is a call, never a function value, so the component has no function reference.
#[test]
fn guard_recovery_u2_the_component_a_nested_wrapper_wraps_is_not_a_function_reference() {
    let source = "function Inner() { return null; }\nconst B = memo(forwardRef(Inner));";
    assert!(function_refs_of_b(source).is_empty());
}

// Guard (tree-sitter.ts:2621-2629): a style function argument is walked as the component's code, its parameter
// default included, and is never named as a function of its own.
#[test]
fn guard_recovery_u2_a_style_function_argument_is_walked_with_its_default() {
    assert_eq!(calls_of_b("const B = styled(Box)((p = dflt()) => paint(p));"), ["dflt", "paint"]);
}

// Guard (tree-sitter.ts:2630-2632, 2637-2642): a chain's non-function argument (`.attrs({...})`) and the template
// are both walked as the component's code, and the member chain records no call.
#[test]
fn guard_recovery_u2_a_chain_argument_and_the_template_are_the_components_code() {
    let source = "const B = styled.div.attrs({ x: pick() })`color: ${tone()};`;";
    assert_eq!(calls_of_b(source), ["pick", "tone"]);
}

// Guard (tree-sitter.ts:2637-2642): a subscript tag (`styled['div']`) is walked through its object, so only the
// template's call is recorded.
#[test]
fn guard_recovery_u2_a_subscript_styled_tag_records_only_its_interpolation_call() {
    assert_eq!(calls_of_b("const B = styled['div']`color: ${pick()};`;"), ["pick"]);
}

// Guard (tree-sitter.ts:2643-2651): a non-null tag (`styled.div!`) is walked through its operand, so only the
// template's call is recorded.
#[test]
fn guard_recovery_u2_a_non_null_styled_tag_records_only_its_interpolation_call() {
    assert_eq!(calls_of_b("const B = styled.div!`color: ${pick()};`;"), ["pick"]);
}
