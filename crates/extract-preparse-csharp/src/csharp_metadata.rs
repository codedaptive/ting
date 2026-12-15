//! C#'s visibility, `static`/`const`/`async` flags and return type from `modifier` children and the `returns`
//! field (csharp.ts at 4fdda779).

use super::CsharpExtractor;
use ::extract_base::is_js_whitespace;
use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;
use ::shared_model::Visibility;
use ::tree_sitter::Node;

/// Containers whose undeclared members default to `internal`.
const TYPE_SCOPES: [&str; 3] = ["compilation_unit", "namespace_declaration", "file_scoped_namespace_declaration"];

impl MetadataHooks for CsharpExtractor {
    /// The first visibility `modifier` decides; without one, interface members are public, top-level types
    /// internal and other members private.
    fn visibility_in(&self, node: Node, source: &WalkSource<'_>) -> Option<Visibility> {
        let declared = modifiers(node, source).into_iter().find_map(|word| match word {
            "public" => Some(Visibility::Public),
            "private" => Some(Visibility::Private),
            "protected" => Some(Visibility::Protected),
            "internal" => Some(Visibility::Internal),
            _ => None,
        });
        Some(declared.unwrap_or_else(|| default_visibility(node)))
    }
    fn is_static_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(modifiers(node, source).contains(&"static"))
    }
    /// `const`, or `static readonly`, which C# code uses for constants that are not compile-time values.
    fn is_const_in(&self, node: Node, source: &WalkSource<'_>) -> bool {
        let words = modifiers(node, source);
        words.contains(&"const") || (words.contains(&"static") && words.contains(&"readonly"))
    }
    fn is_async_in(&self, node: Node, source: &WalkSource<'_>) -> Option<bool> {
        Some(modifiers(node, source).contains(&"async"))
    }
    /// The `returns` type as a chainable class name: none for a built-in or array type; otherwise without a
    /// nullable `?`, generic arguments or namespace, and only when what is left is an identifier.
    fn return_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let returns = node.child_by_field_name("returns")?;
        if matches!(returns.kind(), "predefined_type" | "array_type") {
            return None;
        }
        let text = source.node_text(returns).trim_matches(is_js_whitespace).trim_end_matches('?');
        let plain = strip_angle_groups(text);
        let last = plain.rsplit('.').next().unwrap_or_default().trim_matches(is_js_whitespace);
        is_identifier(last).then(|| last.to_string())
    }
}

fn modifiers<'s>(node: Node, source: &WalkSource<'s>) -> Vec<&'s str> {
    node.children(&mut node.walk())
        .filter(|child| child.kind() == "modifier")
        .map(|child| source.node_text(child))
        .collect()
}

fn default_visibility(node: Node) -> Visibility {
    let container = match node.parent() {
        Some(parent) if parent.kind() == "declaration_list" => parent.parent(),
        parent => parent,
    };
    match container.map(|c| c.kind()) {
        Some("interface_declaration") => Visibility::Public,
        None => Visibility::Internal,
        Some(kind) if TYPE_SCOPES.contains(&kind) => Visibility::Internal,
        Some(_) => Visibility::Private,
    }
}

/// Removes each `<` up to the next `>`, as the fork's `/<[^>]*>/g` does; a nested group leaves its outer `>`.
fn strip_angle_groups(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>') else { break };
        out.push_str(&rest[..open]);
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// `^[A-Za-z_]\w*$` with JavaScript's ASCII `\w`.
fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
