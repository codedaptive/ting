//! The fields every Spring node shares (fork 4fdda779 src/resolution/frameworks/java.ts:258-270,360-379,464-477,
//! 495-508).

use ::shared_model::{Language, Node, NodeKind};

/// A one-line node of `kind` at `line` of `file`, columns 0 to 0, stamped with `updated_at` in epoch milliseconds
/// (the fork's `Date.now()`, passed in by the caller). Callers fill in its id, names, end column and signature.
pub(crate) fn spring_node(file: &str, line: u32, language: Language, kind: NodeKind, updated_at: i64) -> Node {
    Node {
        id: String::new(),
        kind,
        name: String::new(),
        qualified_name: String::new(),
        file_path: file.to_string(),
        language,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at,
    }
}
