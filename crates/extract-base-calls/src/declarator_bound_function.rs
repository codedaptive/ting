//! An anonymous function bound whole by a simple declarator (f2b04c92 tree-sitter.ts:7313-7334, #1669).

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `const NAME = () => {…}` / `= function () {…}` in the JS family: the function is the declarator's whole value and
/// the declarator's name is a plain identifier. A destructuring, a conditional or a parenthesized value is not one.
pub fn declarator_bound_function(node: Node, source: &WalkSource<'_>, language: Language) -> bool {
    if !matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    ) || !matches!(node.kind(), "arrow_function" | "function_expression")
    {
        return false;
    }
    let Some(declarator) = node.parent().filter(|p| p.kind() == "variable_declarator") else {
        return false;
    };
    declarator
        .child_by_field_name("value")
        .is_some_and(|value| source.byte_range(value) == source.byte_range(node))
        && declarator
            .child_by_field_name("name")
            .is_some_and(|name| name.kind() == "identifier")
}
