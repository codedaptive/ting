//! One Express route node (fork 4fdda779 src/resolution/frameworks/express.ts:214-226,252-264).

use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The route `method path` registered at 1-based `line`, spanning columns 0 to `end_column` (UTF-16 units). Its
/// qualified name is `{file}::{METHOD}:{path}`, unlike the shared `route_node`'s `{file}::route:{path}`. It is
/// stamped with `updated_at` (epoch milliseconds), which the caller passes in.
pub(crate) fn express_route_node(
    file: &str,
    line: u32,
    method: &str,
    path: &str,
    end_column: u32,
    language: Language,
    updated_at: i64,
) -> Node {
    let method = method.to_uppercase();
    Node {
        id: format!("route:{file}:{line}:{method}:{path}"),
        kind: NodeKind::Route,
        name: format!("{method} {path}"),
        qualified_name: format!("{file}::{method}:{path}"),
        file_path: file.to_string(),
        language,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column,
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
