use ::tree_sitter::Node;
use extract_base_syntax::named_children;

pub(crate) fn first_of<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    named_children(node).into_iter().find(|c| c.kind() == kind)
}

/// A Rust supertrait bound's trait name node: `Super`, `Deserialize<'de>`, `for<'de> Deserialize<'de>`. A lifetime
/// bound names no trait.
pub(crate) fn rust_trait_bound(bound: Node) -> Option<Node> {
    match bound.kind() {
        "type_identifier" => Some(bound),
        "generic_type" => first_of(bound, "type_identifier"),
        "higher_ranked_trait_bound" => first_of(bound, "generic_type")
            .and_then(|generic| first_of(generic, "type_identifier"))
            .or_else(|| first_of(bound, "type_identifier")),
        _ => None,
    }
}

/// Kotlin `: Bar`, `: Bar()` and `: a.Qux`: the first type identifier of the user type, or of the constructor
/// invocation's user type. A `by` delegation names neither and links nothing.
pub(crate) fn kotlin_delegation<'tree>(named: &[Node<'tree>]) -> Option<Node<'tree>> {
    if let Some(user_type) = named.iter().find(|c| c.kind() == "user_type") {
        return Some(first_of(*user_type, "type_identifier").unwrap_or(*user_type));
    }
    let invocation = named.iter().find(|c| c.kind() == "constructor_invocation")?;
    let user_type = first_of(*invocation, "user_type");
    Some(
        user_type
            .and_then(|u| first_of(u, "type_identifier"))
            .or(user_type)
            .unwrap_or(*invocation),
    )
}
