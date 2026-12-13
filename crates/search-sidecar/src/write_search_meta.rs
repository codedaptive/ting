//! `write_search_meta`: replace the sidecar's `search_meta` row.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::search_meta::SearchMeta;

/// Write `meta` as the one `search_meta` row (`id` 1), replacing the one there. A `store_revision` past `i64::MAX`
/// (SQLite's largest integer) is an error and writes nothing. `content_basis` is written as `stamp_basis` 1, its
/// absence as null.
pub fn write_search_meta(rows: &dyn RowStore, meta: &SearchMeta) -> Result<(), String> {
    let store_revision = match meta.store_revision {
        None => TypedValue::Null,
        Some(revision) => TypedValue::Int(i64::try_from(revision).map_err(|_| {
            format!("search sidecar: store revision {revision} is past SQLite's integers")
        })?),
    };
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Int(1)),
        ("documents".to_string(), TypedValue::Int(meta.documents)),
        (
            "total_tokens".to_string(),
            TypedValue::Int(meta.total_tokens),
        ),
        (
            "base_generation".to_string(),
            TypedValue::Int(meta.base_generation),
        ),
        (
            "delta_generation".to_string(),
            TypedValue::Int(meta.delta_generation),
        ),
        ("store_revision".to_string(), store_revision),
        (
            "stamp_basis".to_string(),
            if meta.content_basis {
                TypedValue::Int(1)
            } else {
                TypedValue::Null
            },
        ),
    ]);
    rows.upsert("search_meta", values, &["id".to_string()])
        .map(|_| ())
        .map_err(|err| format!("search sidecar: writing search_meta: {err}"))
}
