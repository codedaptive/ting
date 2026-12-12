use super::column_source::ColumnSource;
use super::read::{integer, json, optional_integer, optional_parsed, optional_text, parsed, text};
use super::row_error::RowError;
use ::shared::UnresolvedReference;

pub fn unresolved_reference_from_row<R: ColumnSource + ?Sized>(
    row: &R,
) -> Result<UnresolvedReference, RowError> {
    Ok(UnresolvedReference {
        from_node_id: text(row, "from_node_id")?,
        reference_name: text(row, "reference_name")?,
        reference_kind: parsed(row, "reference_kind")?,
        line: integer(row, "line")?,
        column: integer(row, "col")?,
        file_path: optional_text(row, "file_path")?,
        language: optional_parsed(row, "language")?,
        candidates: json(row, "candidates"),
        row_id: optional_integer(row, "id")?,
        type_line: optional_integer(row, "type_line")?,
        type_column: optional_integer(row, "type_col")?,
    })
}
