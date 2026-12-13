//! The name an anonymous function passed to a curried wrapper is bound by (f2b04c92 tree-sitter.ts:7396-7459, #1747).

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `const NAME = factory(...)(function () {…})`, or `{ NAME: factory(...)(fn) }` in an object: the declarator's name
/// node, or the pair's key. The function must be the first argument of a call whose callee is itself a call, the
/// second application of a curried wrapper (`Effect.fn("Session.run")(function* () {…})`, `connect(mapState)(fn)`);
/// one-call forms such as `useMemo(() => …, [])` stay anonymous. JS family only; generators are included.
pub fn curried_wrapper_bound_name<'tree>(node: Node<'tree>, source: &WalkSource<'_>, language: Language) -> Option<Node<'tree>> {
    if !matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    ) || !matches!(node.kind(), "arrow_function" | "function_expression" | "generator_function")
    {
        return None;
    }
    let args = node.parent().filter(|p| p.kind() == "arguments")?;
    if source.byte_range(args.named_child(0)?) != source.byte_range(node) {
        return None;
    }
    let call = args.parent().filter(|p| p.kind() == "call_expression")?;
    call.child_by_field_name("function")
        .filter(|callee| callee.kind() == "call_expression")?;
    let binder = call.parent()?;
    match binder.kind() {
        "pair" => {
            let value = binder.child_by_field_name("value")?;
            (source.byte_range(value) == source.byte_range(call))
                .then(|| binder.child_by_field_name("key"))
                .flatten()
        }
        "variable_declarator" => binder.child_by_field_name("name").filter(|name| name.kind() == "identifier"),
        _ => None,
    }
}
