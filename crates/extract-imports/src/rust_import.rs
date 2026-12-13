//! `rust_import`: one Rust `use` or `extern crate` declaration as an `ImportStatement`.

use super::compact::compact;
use super::statement_at::statement_at;
use super::use_names::use_names;
use super::ImportStatement;
use ::tree_sitter::Node;

/// The statement for `node`, a `use_declaration` or an `extern_crate_declaration` (SPEC rule 63). `from` is always
/// `Some`: the path before the last segment or brace group, empty when there is none. `names` are the paths below
/// `from`; `extern crate a as b` gives `from` empty and `names` `["a as b"]`.
pub(super) fn rust_import(node: Node, content: &str) -> ImportStatement {
    let (from, names) = match node.kind() {
        "extern_crate_declaration" => (String::new(), extern_crate_names(node, content)),
        _ => match node.child_by_field_name("argument") {
            Some(clause) => {
                let from = use_from(clause, content);
                let prefix = format!("{from}::");
                let names = use_names(clause, content)
                    .into_iter()
                    .map(|name| match (from.is_empty(), name.strip_prefix(&prefix)) {
                        (false, Some(below)) => below.to_owned(),
                        _ => name,
                    })
                    .collect();
                (from, names)
            }
            None => (String::new(), Vec::new()),
        },
    };
    statement_at(node, content, Some(from), names)
}

/// The path before the last segment or brace group of a use clause, whitespace dropped; empty when there is none.
/// The path of a `use_as_clause` is its aliased path's own prefix, and a `use_wildcard`'s is the path before `::*`.
fn use_from(clause: Node, content: &str) -> String {
    let path = match clause.kind() {
        "scoped_identifier" | "scoped_use_list" => clause.child_by_field_name("path"),
        "use_as_clause" => clause
            .child_by_field_name("path")
            .and_then(|aliased| aliased.child_by_field_name("path")),
        "use_wildcard" => clause.named_child(0),
        _ => None,
    };
    path.map(|path| compact(path, content)).unwrap_or_default()
}

/// The one name an `extern crate` declaration imports, written `name as alias` when it has an alias.
fn extern_crate_names(node: Node, content: &str) -> Vec<String> {
    let Some(name) = node.child_by_field_name("name") else {
        return Vec::new();
    };
    let name = compact(name, content);
    match node.child_by_field_name("alias") {
        Some(alias) => vec![format!("{name} as {}", compact(alias, content))],
        None => vec![name],
    }
}
