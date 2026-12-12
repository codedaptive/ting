use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{integer, json, optional_integer, text};
use ::shared::UnresolvedReference;

pub fn unresolved_reference_to_columns(
    reference: &UnresolvedReference,
) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("from_node_id", text(&reference.from_node_id)),
        ("reference_name", text(&reference.reference_name)),
        ("reference_kind", text(reference.reference_kind.as_str())),
        ("line", integer(reference.line)),
        ("col", integer(reference.column)),
        (
            "candidates",
            json("candidates", reference.candidates.as_ref())?,
        ),
        (
            "file_path",
            text(reference.file_path.as_deref().unwrap_or("")),
        ),
        (
            "language",
            text(
                reference
                    .language
                    .map_or("unknown", |language| language.as_str()),
            ),
        ),
        ("type_line", optional_integer(reference.type_line)),
        ("type_col", optional_integer(reference.type_column)),
    ])
}
