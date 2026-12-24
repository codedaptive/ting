use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{coordinate, json, optional_text, text};
use crate::reference_tail::{member_tail, reference_name_tail};
use ::shared::Edge;

pub fn edge_to_columns(edge: &Edge) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    let metadata_string = |key: &str| edge.metadata.as_ref()?.get(key)?.as_str();
    let name = metadata_string("refName");
    Ok(vec![
        ("source", text(&edge.source)),
        ("target", text(&edge.target)),
        ("kind", text(edge.kind.as_str())),
        ("metadata", json("metadata", edge.metadata.as_ref())?),
        ("line", coordinate(edge.line)),
        ("col", coordinate(edge.column)),
        (
            "provenance",
            optional_text(edge.provenance.map(|p| p.as_str())),
        ),
        ("ref_name", optional_text(name)),
        (
            "ref_name_tail",
            name.map_or(SqlValue::Null, |name| {
                let kind = metadata_string("refKind").unwrap_or_else(|| edge.kind.as_str());
                SqlValue::Text(reference_name_tail(name, Some(kind)))
            }),
        ),
        ("ref_member_tail", optional_text(name.map(member_tail))),
    ])
}
