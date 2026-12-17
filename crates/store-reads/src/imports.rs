use crate::json_ref_name;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Edge;
use std::collections::HashMap;
use store_connection::Database;
use store_kit::StoreError;
use store_query::projected;
use store_query::text_column;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_row::edge_from_row;
use store_row::ColumnSource;
use store_row::RowError;
use store_row::SqlValue;
use store_types::ImportInto;

/// An `edges` row as its `id` and its `Edge`; a row whose `id` is not an integer is `RowError::WrongType`.
pub fn id_and_edge<R: ColumnSource + ?Sized>(row: &R) -> Result<(i64, Edge), RowError> {
    let id = match row.column("id") {
        Some(SqlValue::Integer(id)) => *id,
        found => {
            return Err(RowError::WrongType {
                column: "id",
                expected: "integer",
                found: found.cloned().unwrap_or(SqlValue::Null),
            })
        }
    };
    Ok((id, edge_from_row(row)?))
}

/// `imports_into`: importing edges into a target, with the source file and written module specifier.
pub fn imports_into(db: &Database, target_id: &str, except_file: &str) -> Result<Vec<ImportInto>, StoreError> {
    let rows = db.rows();
    let rows = rows.as_ref();
    let predicate =
        StoragePredicate::And(vec![text_eq("edges", "target", target_id), text_eq("edges", "kind", "imports")]);
    let edges = projected(rows, "edges", &["source", "metadata"], &predicate)?;
    let ids = edges.iter().map(|row| text_column(row, "source")).collect::<Result<Vec<_>, _>>()?;
    let mut sources = HashMap::new();
    // The Kit has no join: fetch only the source context for the selected edges.
    for source in text_in_chunks("nodes", "id", &ids) {
        let predicate = StoragePredicate::And(vec![
            source,
            StoragePredicate::Neq(Column::new("nodes", "file_path"), TypedValue::Text(except_file.into())),
        ]);
        for row in projected(rows, "nodes", &["id", "file_path", "language"], &predicate)? {
            let language = text_column(&row, "language")?;
            let context = ImportInto {
                file_path: text_column(&row, "file_path")?.to_owned(),
                language: language.parse().map_err(|_| {
                    StoreError::Row(RowError::UnknownValue { column: "language", value: language.into() })
                })?,
                ref_name: None,
            };
            sources.insert(text_column(&row, "id")?.to_owned(), context);
        }
    }
    let mut found = Vec::new();
    for row in &edges {
        if let Some(context) = sources.get(text_column(row, "source")?) {
            let ref_name = match row.get("metadata") {
                Some(SqlValue::Text(metadata)) => match json_ref_name(metadata) {
                    Some(SqlValue::Text(name)) => Some(name),
                    _ => None,
                },
                _ => None,
            };
            found.push(ImportInto { ref_name, ..context.clone() });
        }
    }
    Ok(found)
}
