//! `use_names`: the paths one Rust use clause imports, with brace groups flattened.

use super::compact::compact;
use ::tree_sitter::Node;

/// Each full path `clause` (a `use` declaration's argument, or one item of a brace group) imports, in source order,
/// whitespace dropped: a `use_list` gives each item's paths, a `scoped_use_list` prefixes its group's paths with
/// `path::`, a `use_as_clause` is written `path as alias`, and any other clause (a path, `self`, a `use_wildcard`
/// such as `a::*`) is its own text. Comments inside a group are skipped.
pub(super) fn use_names(clause: Node, content: &str) -> Vec<String> {
    match clause.kind() {
        "use_list" => {
            let mut cursor = clause.walk();
            let items: Vec<Node> = clause
                .named_children(&mut cursor)
                .filter(|item| !item.is_extra())
                .collect();
            items
                .into_iter()
                .flat_map(|item| use_names(item, content))
                .collect()
        }
        "scoped_use_list" => {
            let group = clause
                .child_by_field_name("list")
                .map(|list| use_names(list, content))
                .unwrap_or_default();
            match clause.child_by_field_name("path") {
                Some(path) => {
                    let prefix = compact(path, content);
                    group
                        .into_iter()
                        .map(|name| format!("{prefix}::{name}"))
                        .collect()
                }
                None => group,
            }
        }
        "use_as_clause" => match (
            clause.child_by_field_name("path"),
            clause.child_by_field_name("alias"),
        ) {
            (Some(path), Some(alias)) => vec![format!(
                "{} as {}",
                compact(path, content),
                compact(alias, content)
            )],
            _ => vec![compact(clause, content)],
        },
        _ => vec![compact(clause, content)],
    }
}
