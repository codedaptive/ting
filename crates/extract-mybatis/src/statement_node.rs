//! `statement_node`: the method node the fork's `extractMapper` makes for one statement.

use ::source_model::js::line_number;
use super::{build_signature, preview_sql, qualify_statement, Statement};
use ::kernel::ids::node_id;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The method node for `stmt` with statement id `id`, in a mapper with `namespace`, of `units` (the
/// comment-stripped text, whose `line_starts` are `starts`) at `file_path`. Its id hashes the statement's offset in
/// place of a line (`node_id(path, "method", qualified name, offset)`), so two statements sharing a qualified name
/// and a start line (a vendor-split `databaseId` pair on one line) still get two ids. `start_line` and `end_line`
/// are the lines of the element's start and of the offset just past it; both columns are 0; the docstring is
/// `preview_sql` of the body, empty included.
pub(crate) fn statement_node(
    file_path: &str,
    units: &[u16],
    namespace: &str,
    id: &str,
    stmt: &Statement,
    starts: &[usize],
    updated_at: i64,
) -> Node {
    let (qualified_name, name) = qualify_statement(namespace, id);
    let offset = u32::try_from(stmt.span.start).unwrap_or(u32::MAX);
    Node {
        id: node_id(file_path, "method", &qualified_name, offset),
        kind: NodeKind::Method,
        name,
        qualified_name,
        file_path: file_path.to_string(),
        language: Language::Xml,
        start_line: line_number(starts, stmt.span.start),
        end_line: line_number(starts, stmt.span.end),
        start_column: 0,
        end_column: 0,
        docstring: Some(preview_sql(&units[stmt.body.clone()])),
        signature: Some(build_signature(&stmt.verb, &units[stmt.attrs.clone()])),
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
