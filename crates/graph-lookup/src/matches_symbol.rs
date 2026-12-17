//! `matches_symbol`: whether a node is what a symbol query names.

use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

use super::rust_path_prefixes::RUST_PATH_PREFIXES;
use super::scope_text::{
    canonical_scope, scope_parts, split_arity, trailing_arity, without_arity, without_extension,
};

/// Languages whose modules are files or folders and never appear in a qualified name, so a path qualifier can
/// stand for the module a method's type sits in: `stage_apply::run`, `views.get`, a Go `format.price`.
const PATH_MODULE_LANGUAGES: [Language; 3] = [Language::Rust, Language::Python, Language::Go];

/// Kinds that are members of a type: the scope right above them is that type.
const TYPE_MEMBER_KINDS: [NodeKind; 4] = [
    NodeKind::Method,
    NodeKind::Property,
    NodeKind::Field,
    NodeKind::EnumMember,
];

/// Whether `node` satisfies `symbol`. A bare query matches the name (or a file's basename without extension). A
/// qualified one needs the name to be its last part, then: (1) the qualified name ends with the query on a scope
/// boundary, both canonicalised (so `Format::Price` is not found inside `LegacyFormat::Price`, fork #2908); or
/// (2) every qualifier is a segment of the file path, which for a type member only counts where paths are
/// modules (Rust, Python, Go) or the last qualifier is the member's own type; or (3) leading qualifiers name the
/// package in the path and the rest end the node's scope (`refresh.Discovery.refresh`); or, for Go, (4) a
/// qualifier names the package the file declares, read through `go_package_of` only where it can decide. An
/// Erlang arity (`fn/3`) must equal the node's when the node's qualified name carries one.
pub fn matches_symbol(
    node: &Node,
    symbol: &str,
    go_package_of: Option<&dyn Fn(&str) -> Option<String>>,
) -> bool {
    let mut symbol = symbol;
    if let Some((head, arity)) = split_arity(symbol) {
        if let Some(node_arity) = trailing_arity(&node.qualified_name) {
            if node_arity != arity {
                return false;
            }
            symbol = head;
        }
    }
    if node.name == symbol
        || (node.kind == NodeKind::File && without_extension(&node.name) == symbol)
    {
        return true;
    }
    if !super::is_qualified_symbol(symbol) {
        return false;
    }
    let parts = scope_parts(symbol);
    if parts.len() < 2 || node.name != parts[parts.len() - 1] {
        return false;
    }

    let canonical_query = canonical_scope(symbol);
    let canonical_node = canonical_scope(without_arity(&node.qualified_name));
    if canonical_node == canonical_query || canonical_node.ends_with(&format!(".{canonical_query}"))
    {
        return true;
    }

    let hints: Vec<&str> = parts[..parts.len() - 1]
        .iter()
        .copied()
        .filter(|p| !RUST_PATH_PREFIXES.contains(p))
        .collect();
    if hints.is_empty() {
        return false;
    }
    let segments: Vec<&str> = node
        .file_path
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    let in_path = |hint: &str| {
        segments
            .iter()
            .any(|seg| *seg == hint || without_extension(seg) == hint)
    };
    let mut scope: Vec<&str> = canonical_node.split('.').collect();
    scope.pop();
    let path_can_name = !TYPE_MEMBER_KINDS.contains(&node.kind)
        || PATH_MODULE_LANGUAGES.contains(&node.language)
        || match scope.last() {
            None => true,
            Some(last) => *last == hints[hints.len() - 1],
        };
    if path_can_name && hints.iter().all(|h| in_path(h)) {
        return true;
    }

    let mut splits = Vec::new();
    for k in 1..hints.len() {
        let inner = &hints[k..];
        if scope.len() < inner.len() || scope[scope.len() - inner.len()..] != *inner {
            continue;
        }
        if hints[..k].iter().all(|h| in_path(h)) {
            return true;
        }
        splits.push(k);
    }

    let Some(go_package_of) = go_package_of else {
        return false;
    };
    if node.language != Language::Go || (!scope.is_empty() && splits.is_empty()) {
        return false;
    }
    let Some(declared) = go_package_of(&node.file_path) else {
        return false;
    };
    let names_package = |hint: &str| hint == declared || in_path(hint);
    if scope.is_empty() && hints.iter().all(|h| names_package(h)) {
        return true;
    }
    splits
        .iter()
        .any(|&k| hints[..k].iter().all(|h| names_package(h)))
}
