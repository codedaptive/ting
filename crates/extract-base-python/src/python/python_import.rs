//! extractImport, fork 4fdda779 languages/python.ts:76-86.

use ::tree_sitter::Node;
use extract_base_context::{ImportHookOutcome, ImportInfo};
use extract_base_positions::WalkSource;
use extract_base_syntax::is_js_whitespace;

/// A `from <module> import ...` statement is handled as an import of its `module_name`, signed by the trimmed
/// statement text. Every other statement (`import a, b`) is `Absent`, the fork's `return null`: the walker's common
/// path then creates one import node per module it names, each signed with the whole statement.
pub(crate) fn python_import(node: Node, statement_source: &WalkSource<'_>) -> ImportHookOutcome {
    let module = node
        .child_by_field_name("module_name")
        .filter(|_| node.kind() == "import_from_statement");
    match module {
        Some(module) => ImportHookOutcome::Handled(ImportInfo {
            module_name: statement_source.node_text(module).to_string(),
            signature: statement_source.node_text(node).trim_matches(is_js_whitespace).to_string(),
            handled_refs: false,
        }),
        None => ImportHookOutcome::Absent,
    }
}
