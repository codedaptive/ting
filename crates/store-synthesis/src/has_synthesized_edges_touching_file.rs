use crate::synthesized_edges;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use serde_json::Value;
use shared::Edge;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_connection::Database;
use store_kit::StoreError;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_types::BatchReport;
use store_types::SynthesisReplaceReport;
use store_writes::delete_edge_rows;
use store_writes::insert_edges;

/// `has_synthesized_edges_touching_file`: whether a file takes part in any synthesized edge.
pub fn has_synthesized_edges_touching_file(db: &Database, path: &str) -> Result<bool, StoreError> {
    let rows = db.rows();
    let nodes = rows
        .query_projected("nodes", &["id"], Some(&text_eq("nodes", "file_path", path)), &[], None, None)
        .map_err(StoreError::Kit)?;
    let ids: BTreeSet<&str> = nodes
        .iter()
        .filter_map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    let (low, high) = (format!("{path}:"), format!("{path};"));
    Ok(synthesized_edges(rows.as_ref(), &["source", "target", "metadata"])?.iter().any(|edge| {
        let endpoint = |column| matches!(edge.get(column), Some(TypedValue::Text(id)) if ids.contains(id.as_str()));
        endpoint("source")
            || endpoint("target")
            || matches!(edge.get("metadata"), Some(TypedValue::Text(metadata))
                    if registered_at(metadata).is_some_and(|site| site >= low && site < high))
    }))
}

/// The metadata's top-level `registeredAt` when it is a JSON string.
fn registered_at(metadata: &str) -> Option<String> {
    match serde_json::from_str::<Value>(metadata).ok()?.get("registeredAt")? {
        Value::String(site) => Some(site.clone()),
        _ => None,
    }
}

/// True when `metadata` parses as a JSON object whose top-level `synthesizedBy` is present and not `null`. This is
/// the fork's `SYNTHESIZED_EDGE` test (fork 4fdda779, `src/db/synthesis-stage.ts`): `CASE WHEN json_valid(metadata)
/// THEN json_extract(metadata, '$.synthesizedBy') END IS NOT NULL`, where any non-null value counts, `false` and `0`
/// included, and text that is not JSON never does.
pub fn is_synthesized(metadata: &str) -> bool {
    serde_json::from_str::<Value>(metadata)
        .ok()
        .and_then(|value| value.get("synthesizedBy").map(|by| !by.is_null()))
        .unwrap_or(false)
}

/// The new edges inserted per step: the fork's chunk size (fork 4fdda779, `SynthesisStage.publish`), where the fork
/// yields to its event loop between chunks. Here every chunk is in the one transaction.
const INSERT_CHUNK: usize = 2000;

/// `replace_synthesized_edges`: swap the whole synthesized edge set and the files it was read from.
pub fn replace_synthesized_edges(
    db: &Database,
    edges: &[Edge],
    input_files: &[&str],
) -> Result<SynthesisReplaceReport, StoreError> {
    db.write_transaction(|rows| {
        let ids: Vec<i64> = synthesized_edges(rows, &["id", "metadata"])?
            .iter()
            .filter_map(|row| match row.get("id") {
                Some(TypedValue::Int(id)) => Some(*id),
                _ => None,
            })
            .collect();
        let removed_edges = delete_edge_rows(rows, &ids)?;
        let mut written = BatchReport::default();
        for chunk in edges.chunks(INSERT_CHUNK) {
            insert_edges(rows, chunk, &mut written)?;
        }
        Ok(SynthesisReplaceReport {
            removed_edges,
            inserted_edges: written.edges,
            duplicate_edges: written.duplicate_edges,
            inputs: replace_synthesis_inputs(rows, input_files)?,
        })
    })
}

/// Delete every `synthesis_inputs` row, then insert each distinct path of `input_files` that `files` holds. Returns
/// the rows inserted.
fn replace_synthesis_inputs(rows: &dyn RowStore, input_files: &[&str]) -> Result<usize, StoreError> {
    rows.delete("synthesis_inputs", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
    let mut inserted = 0;
    for predicate in text_in_chunks("files", "path", input_files) {
        let indexed =
            rows.query_projected("files", &["path"], Some(&predicate), &[], None, None).map_err(StoreError::Kit)?;
        for path in indexed.into_iter().filter_map(|row| row.get("path").cloned()) {
            rows.insert("synthesis_inputs", BTreeMap::from([("file_path".to_string(), path)]))
                .map_err(StoreError::Kit)?;
            inserted += 1;
        }
    }
    Ok(inserted)
}
