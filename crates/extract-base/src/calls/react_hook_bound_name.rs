//! The declarator a React handler hook binds an anonymous function to (f2b04c92 tree-sitter.ts:7366-7394, 766).

use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `const NAME = useCallback(<node>, [...])` (also `React.useCallback`, `useEffectEvent`, `useEvent`): the declarator's
/// name node, when the arrow or function expression is the hook call's first argument and the call's value is bound
/// directly by the declarator. JS family only; `useMemo` / `useEffect` callbacks are computations, not handlers.
pub fn react_hook_bound_name<'tree>(node: Node<'tree>, source: &WalkSource<'_>, language: Language) -> Option<Node<'tree>> {
    if !matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    ) || !matches!(node.kind(), "arrow_function" | "function_expression")
    {
        return None;
    }
    let args = node.parent().filter(|p| p.kind() == "arguments")?;
    if source.byte_range(args.named_child(0)?) != source.byte_range(node) {
        return None;
    }
    let call = args.parent().filter(|p| p.kind() == "call_expression")?;
    let callee = call.child_by_field_name("function")?;
    let hook = source.node_text(callee);
    let hook = hook.strip_prefix("React.").unwrap_or(hook);
    if !matches!(hook, "useCallback" | "useEffectEvent" | "useEvent") {
        return None;
    }
    call.parent()
        .filter(|p| p.kind() == "variable_declarator")?
        .child_by_field_name("name")
        .filter(|name| name.kind() == "identifier")
}
