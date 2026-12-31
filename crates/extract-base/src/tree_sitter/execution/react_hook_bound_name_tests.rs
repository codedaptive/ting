// codechi:test zit
//! Sibling tests for `react_hook_bound_name` (f2b04c92 tree-sitter.ts:7366-7394, reactHookBoundName 7372, the hook
//! pattern 766) on native TypeScript parses.

use super::react_hook_bound_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "const onClick = useCallback(() => {}, []); \
                      const h = React.useCallback(function () {}, []); \
                      const e = useEffectEvent(() => 1); const v = useEvent(() => 2); \
                      const m = useMemo(() => 3, []); const s = useCallback(a, () => 4); \
                      x = useCallback(() => 5); const [p] = useCallback(() => 6); const w = wrap(() => 7);";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The declarator name the function of `kind` written as `text` is bound to under `language`.
fn bound(language: Language, kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the function");
        let name = react_hook_bound_name(node, &WalkSource::utf8(SOURCE), language);
        answer = Some(name.map(|n| SOURCE[n.byte_range()].to_string()));
    });
    answer.expect("the fixture parsed")
}

fn ts(kind: &str, text: &str) -> Option<String> {
    bound(Language::Typescript, kind, text)
}

// tree-sitter.ts:7372-7394: `const NAME = useCallback(() => …, [])` binds the arrow to `NAME`.
#[test]
fn a_use_callback_arrow_is_bound_to_its_declarator() {
    assert_eq!(ts("arrow_function", "() => {}").as_deref(), Some("onClick"));
}

// tree-sitter.ts:766 (`/^(?:React\.)?use(?:Callback|EffectEvent|Event)$/`): `React.useCallback` and a function
// expression bind the same way.
#[test]
fn a_react_namespaced_hook_with_a_function_expression_is_bound() {
    assert_eq!(ts("function_expression", "function () {}").as_deref(), Some("h"));
}

// tree-sitter.ts:766: `useEffectEvent` and `useEvent` are handler hooks too.
#[test]
fn effect_event_and_event_hooks_are_bound() {
    assert_eq!(ts("arrow_function", "() => 1").as_deref(), Some("e"));
    assert_eq!(ts("arrow_function", "() => 2").as_deref(), Some("v"));
}

// tree-sitter.ts:766: `useMemo` computes a value; its callback is no handler.
#[test]
fn a_use_memo_callback_is_not_bound() {
    assert_eq!(ts("arrow_function", "() => 3"), None);
}

// tree-sitter.ts:7383-7384: only the hook call's first argument is the handler.
#[test]
fn a_later_argument_is_not_bound() {
    assert_eq!(ts("arrow_function", "() => 4"), None);
}

// tree-sitter.ts:7389-7392: the call's value must be bound directly by a declarator whose name is an identifier.
#[test]
fn an_assignment_or_destructuring_binding_is_not_bound() {
    assert_eq!(ts("arrow_function", "() => 5"), None);
    assert_eq!(ts("arrow_function", "() => 6"), None);
}

// tree-sitter.ts:7387-7388: any other callee is no handler hook.
#[test]
fn another_callee_is_not_bound() {
    assert_eq!(ts("arrow_function", "() => 7"), None);
}

// tree-sitter.ts:7373-7380: JS family only; the JS languages bind, any other language does not.
#[test]
fn only_the_js_family_binds() {
    assert_eq!(bound(Language::Javascript, "arrow_function", "() => {}").as_deref(), Some("onClick"));
    assert_eq!(bound(Language::Tsx, "arrow_function", "() => {}").as_deref(), Some("onClick"));
    assert_eq!(bound(Language::Python, "arrow_function", "() => {}"), None);
}

// tree-sitter.ts:7381: only an arrow function or function expression is bound.
#[test]
fn a_node_that_is_no_function_is_not_bound() {
    assert_eq!(ts("identifier", "a"), None);
}
