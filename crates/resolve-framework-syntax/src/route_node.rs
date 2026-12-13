//! Construct a route with its original source line and UTF-16 match width; columns start at zero. The caller stamps
//! `updated_at`.

use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use std::ops::Range;

pub fn route_node(
    file: &str,
    original: &str,
    matched: Range<usize>,
    verb: &str,
    path: &str,
    updated_at: i64,
) -> Node {
    let line = u32::try_from(
        original[..matched.start]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count(),
    )
    .unwrap_or(u32::MAX)
    .saturating_add(1);
    let path = if path.is_empty() { "/" } else { path };
    Node {
        id: format!("route:{file}:{line}:{verb}:{path}"),
        kind: NodeKind::Route,
        name: format!("{verb} {path}"),
        qualified_name: format!("{file}::route:{path}"),
        file_path: file.to_string(),
        language: Language::Swift,
        start_line: line,
        end_line: line,
        start_column: 0,
        // Comment blanking preserves byte offsets, not UTF-16 widths. Count the unblanked match.
        end_column: u32::try_from(original[matched].encode_utf16().count()).unwrap_or(u32::MAX),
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
