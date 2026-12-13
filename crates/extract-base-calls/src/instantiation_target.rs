//! Constructor names shared by instantiation refs and anonymous-class supertype refs.
//! Normalization follows f2b04c92 tree-sitter.ts:6556-6642.

use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::scala_base_type_name;

/// The class a construction names and the node naming it: a Go composite literal's named type with its package
/// (`pkga.Widget`, generic arguments dropped), a Scala instance's base type name (`new Monoid[Int] {…}` is `Monoid`,
/// `new { … }` names nothing), and otherwise the constructor's text without type arguments, VB.NET `(Of …)` or
/// namespace (`new ns.Foo<T>()` is `Foo`).
pub fn instantiation_target<'t>(node: Node<'t>, source: &WalkSource<'_>, language: Language) -> Option<(String, Node<'t>)> {
    let ctor = node
        .child_by_field_name("constructor")
        .or_else(|| node.child_by_field_name("type"))
        .or_else(|| node.child_by_field_name("name"))
        .or_else(|| node.named_child(0))?;
    let text = source.node_text(ctor);
    if node.kind() == "composite_literal" {
        if !matches!(ctor.kind(), "type_identifier" | "qualified_type") {
            return None;
        }
        let text = text.trim();
        let name = text.find('[').filter(|at| *at > 0).map_or(text, |at| text[..at].trim());
        return (!name.is_empty()).then(|| (name.into(), ctor));
    }
    if node.kind() == "instance_expression" {
        return scala_base_type_name(Some(ctor), source)
            .filter(|name| !name.is_empty())
            .map(|name| (name, ctor));
    }
    let mut name = text.find('<').filter(|at| *at > 0).map_or(text, |at| &text[..at]);
    if language == Language::Vbnet {
        name = name.find('(').filter(|at| *at > 0).map_or(name, |at| &name[..at]);
    }
    let last_separator = match (name.rfind('.'), name.rfind("::")) {
        (Some(dot), Some(colons)) => Some(dot.max(colons)),
        (dot, colons) => dot.or(colons),
    };
    if let Some(at) = last_separator {
        let rest = &name[at + 1..];
        name = rest.strip_prefix([':', '.']).unwrap_or(rest);
    }
    let name = name.trim();
    (!name.is_empty()).then(|| (name.into(), ctor))
}
