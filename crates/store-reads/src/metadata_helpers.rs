use persistence_kit::Column;
use persistence_kit::OrderClause;
use serde::de::IgnoredAny;
use store_connection::Database;
use store_kit::StoreError;
use store_row::sql_row;
use store_row::RowError;
use store_row::SqlValue;

/// Extract the first top-level `refName` with SQLite's storage class: decode strings, compact arrays/objects
/// without rewriting keys, number spellings or string escapes, and retain numeric/boolean scalars for SQL's
/// dotted-prefix coercion. The Kit has no JSON expression, so this mirrors that extraction in Rust.
pub fn json_ref_name(metadata: &str) -> Option<SqlValue> {
    // IgnoredAny validates the entire document without converting large numbers or collapsing duplicate keys.
    serde_json::from_str::<IgnoredAny>(metadata).ok()?;
    let mut remaining = metadata.trim_start().strip_prefix('{')?.trim_start();
    while !remaining.starts_with('}') {
        let mut keys = serde_json::Deserializer::from_str(remaining).into_iter::<String>();
        let key = keys.next()?.ok()?;
        remaining = remaining[keys.byte_offset()..].trim_start().strip_prefix(':')?.trim_start();
        let mut values = serde_json::Deserializer::from_str(remaining).into_iter::<IgnoredAny>();
        values.next()?.ok()?;
        let end = values.byte_offset();
        let raw = &remaining[..end];
        if key == "refName" {
            return match raw.as_bytes().first()? {
                b'"' => serde_json::from_str(raw).ok().map(SqlValue::Text),
                b'[' | b'{' => Some(SqlValue::Text(compact(raw))),
                b't' => Some(SqlValue::Integer(1)),
                b'f' => Some(SqlValue::Integer(0)),
                b'n' => None,
                _ => raw
                    .parse::<i64>()
                    .map(SqlValue::Integer)
                    .ok()
                    .or_else(|| raw.parse::<f64>().ok().map(SqlValue::Real)),
            };
        }
        remaining = remaining[end..].trim_start();
        if let Some(rest) = remaining.strip_prefix(',') {
            remaining = rest.trim_start();
        }
    }
    None
}

/// SQLite's JSON text compaction removes only JSON whitespace outside strings, preserving lexical contents.
fn compact(raw: &str) -> String {
    let mut result = String::with_capacity(raw.len());
    let (mut quoted, mut escaped) = (false, false);
    for c in raw.chars() {
        if quoted {
            result.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = false;
            }
        } else if c == '"' {
            quoted = true;
            result.push(c);
        } else if !matches!(c, ' ' | '\t' | '\n' | '\r') {
            result.push(c);
        }
    }
    result
}

/// `last_indexed_at`: the most recent indexed file timestamp.
pub fn last_indexed_at(db: &Database) -> Result<Option<i64>, StoreError> {
    // For this non-null integer column, descending order and one row give MAX through the Kit's projection
    // API. The existing indexed_at index serves that order without reading whole file records.
    let order = [OrderClause::descending(Column::new("files", "indexed_at"))];
    let found =
        db.rows().query_projected("files", &["indexed_at"], None, &order, Some(1), None).map_err(StoreError::Kit)?;
    found
        .into_iter()
        .next()
        .map(|row| {
            let row = sql_row(row).map_err(StoreError::Row)?;
            match row.get("indexed_at") {
                Some(SqlValue::Integer(value)) => Ok(*value),
                Some(other) => Err(StoreError::Row(RowError::WrongType {
                    column: "indexed_at",
                    expected: "integer",
                    found: other.clone(),
                })),
                None => Err(StoreError::Row(RowError::MissingColumn { column: "indexed_at" })),
            }
        })
        .transpose()
}

/// `max_edge_id`: the largest id among the stored edges.
pub fn max_edge_id(db: &Database) -> Result<i64, StoreError> {
    // Descending primary-key order and a one-column, one-row projection implement MAX without raw SQL.
    // Read live rows, not the allocation sequence: deleting the highest edge changes this answer.
    let order = [OrderClause::descending(Column::new("edges", "id"))];
    let found = db.rows().query_projected("edges", &["id"], None, &order, Some(1), None).map_err(StoreError::Kit)?;
    let Some(row) = found.into_iter().next() else {
        return Ok(0);
    };
    let row = sql_row(row).map_err(StoreError::Row)?;
    match row.get("id") {
        Some(SqlValue::Integer(id)) => Ok(*id),
        found => Err(StoreError::Row(RowError::WrongType {
            column: "id",
            expected: "integer",
            found: found.cloned().unwrap_or(SqlValue::Null),
        })),
    }
}
