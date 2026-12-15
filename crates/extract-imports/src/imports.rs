//! `imports`: every import statement in a Rust or Python file (SPEC rule 63).

use super::python_import::python_import;
use super::rust_import::rust_import;
use super::ImportsAnswer;
use extract_xiu::xiu_tree;
use ::shared_model::Language;

/// Every import statement in `content`, at any depth, in document order (SPEC rule 63); `Unsupported` for a
/// language other than Rust or Python. The tree is walked in pre-order and an import node's own children are not
/// entered, since no import nests inside another.
pub fn imports(content: &str, language: Language) -> ImportsAnswer {
    let Some(tree) = xiu_tree(content, language) else {
        return ImportsAnswer::Unsupported;
    };
    let mut found = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let statement = match node.kind() {
            "use_declaration" | "extern_crate_declaration" => Some(rust_import(node, content)),
            "import_statement" | "import_from_statement" | "future_import_statement" => {
                Some(python_import(node, content))
            }
            _ => None,
        };
        let enter = statement.is_none();
        found.extend(statement);
        if enter && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return ImportsAnswer::Imports(found);
            }
        }
    }
}
