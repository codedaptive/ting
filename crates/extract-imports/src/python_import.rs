//! `python_import`: one Python import statement as an `ImportStatement`.

use super::compact::compact;
use super::statement_at::statement_at;
use super::ImportStatement;
use ::tree_sitter::Node;

/// The statement for `node`, an `import_statement`, `import_from_statement` or `future_import_statement` (SPEC rule
/// 63). `from` is `None` for `import a, b`, `"__future__"` for a future import, and otherwise the module as written,
/// relative dots kept. `names` are each imported name, `a as b` for an alias, `*` for a wildcard.
pub(super) fn python_import(node: Node, content: &str) -> ImportStatement {
    let from = match node.kind() {
        "import_statement" => None,
        "future_import_statement" => Some("__future__".to_owned()),
        _ => Some(
            node.child_by_field_name("module_name")
                .map(|module| compact(module, content))
                .unwrap_or_default(),
        ),
    };
    let mut cursor = node.walk();
    let mut names: Vec<String> = node
        .children_by_field_name("name", &mut cursor)
        .map(|name| python_name(name, content))
        .collect();
    if node
        .named_children(&mut cursor)
        .any(|child| child.kind() == "wildcard_import")
    {
        names.push("*".to_owned());
    }
    statement_at(node, content, from, names)
}

/// One imported name, whitespace dropped, written `name as alias` for an `aliased_import`.
fn python_name(name: Node, content: &str) -> String {
    match (
        name.child_by_field_name("name"),
        name.child_by_field_name("alias"),
    ) {
        (Some(path), Some(alias)) if name.kind() == "aliased_import" => {
            format!("{} as {}", compact(path, content), compact(alias, content))
        }
        _ => compact(name, content),
    }
}
