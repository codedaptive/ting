// codechi:test zit
//! `react_component_hoc`: whether a declarator's value declares a React component, and its inline render function
//! (f2b04c92 tree-sitter.ts:2475-2502, isTypedStyledTemplate 2517-2538), read on the TSX grammar's own parse.

use super::react_component_hoc;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

/// `None`: no wrapper; `Some(None)`: a wrapper without an inline render; `Some(Some(kind))`: the render's kind.
fn verdict(source: &str) -> Option<Option<String>> {
    let mut verdict = None;
    with_syntax("tsx", source, |root| {
        let value = find(root, "variable_declarator")
            .and_then(|d| d.child_by_field_name("value"))
            .expect("declarator value");
        verdict = Some(react_component_hoc(value, &WalkSource::utf8(source)).map(|inner| inner.map(|n| n.kind().to_string())));
    });
    verdict.expect("verdict")
}

fn render(kind: &str) -> Option<Option<String>> {
    Some(Some(kind.to_string()))
}

// tree-sitter.ts:2488-2501: `memo` with an inline arrow returns that arrow as the render.
#[test]
fn memo_of_an_inline_arrow_returns_the_arrow() {
    assert_eq!(verdict("const B = memo(() => null);"), render("arrow_function"));
}

// tree-sitter.ts:2488-2501: `React.forwardRef` with a function expression returns it.
#[test]
fn react_forward_ref_of_a_function_expression_returns_it() {
    assert_eq!(
        verdict("const B = React.forwardRef(function Inner(p, r) { return null; });"),
        render("function_expression")
    );
}

// tree-sitter.ts:2494-2499: the first arrow or function-expression argument is the render, wherever it sits.
#[test]
fn the_first_inline_function_argument_is_the_render() {
    assert_eq!(verdict("const B = memo(Imported, () => true);"), render("arrow_function"));
}

// tree-sitter.ts:2493-2501: a wrapper over an identifier has no inline render.
#[test]
fn memo_of_an_identifier_has_no_render() {
    assert_eq!(verdict("const B = memo(Imported);"), Some(None));
}

// tree-sitter.ts:2482-2485: a styled member tag is a component with no render.
#[test]
fn a_styled_member_tag_is_a_component_without_a_render() {
    assert_eq!(verdict("const B = styled.button`color: red;`;"), Some(None));
}

// tree-sitter.ts:2482-2485: a styled call tag is a component with no render.
#[test]
fn a_styled_call_tag_is_a_component_without_a_render() {
    assert_eq!(verdict("const B = styled(Base)`color: red;`;"), Some(None));
}

// tree-sitter.ts:2477, 2517-2538: a typed styled template reads as comparisons and is a component with no render.
#[test]
fn a_typed_styled_template_is_a_component_without_a_render() {
    assert_eq!(verdict("const B = styled.div<Props>`color: red;`;"), Some(None));
}

// tree-sitter.ts:2533-2537: the same comparisons around a tag that is not `styled` are no wrapper.
#[test]
fn a_typed_template_on_another_tag_is_not_a_wrapper() {
    assert_eq!(verdict("const B = css.div<Props>`color: red;`;"), None);
}

// tree-sitter.ts:2533-2537: comparisons whose right end is not a template are no wrapper.
#[test]
fn styled_comparisons_without_a_template_are_not_a_wrapper() {
    assert_eq!(verdict("const B = styled < a > b;"), None);
}

// tree-sitter.ts:2478, 2487: a call to anything but a HOC or a styled tag is no wrapper, nor is a non-call.
#[test]
fn other_calls_and_values_are_not_wrappers() {
    assert_eq!(
        [verdict("const B = useCallback(() => 1);"), verdict("const B = styledFoo(x);"), verdict("const B = 42;")],
        [None, None, None]
    );
}
