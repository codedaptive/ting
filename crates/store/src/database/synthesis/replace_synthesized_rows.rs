use persistence_kit::{RowStore, StorageRow, TypedValue};

use super::is_synthesized::is_synthesized;
use ::shared::Edge;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::database::synthesis::synthesis_replace_report::SynthesisReplaceReport;
use crate::database::synthesis::synthesized_edges::synthesized_edges;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::delete_edge_rows::delete_edge_rows;
use crate::database::writes::insert_edges::insert_edges;

const INSERT_CHUNK: usize = 2000;
const COLUMNS: &[&str] = &["id", "metadata"];

pub(super) fn replace_synthesized_rows(
    rows: &dyn RowStore,
    scope: Option<&[&str]>,
    edges: &[Edge],
    input_files: &[&str],
) -> Result<SynthesisReplaceReport, StoreError> {
    let old = match scope {
        Some(paths) => scoped_edges(rows, paths)?,
        None => synthesized_edges(rows, COLUMNS)?,
    };
    let ids: Vec<i64> = old.iter().filter_map(|row| match row.get("id") {
        Some(TypedValue::Int(id)) => Some(*id),
        _ => None,
    }).collect();
    let removed_edges = delete_edge_rows(rows, &ids)?;
    let mut written = BatchReport::default();
    for chunk in edges.chunks(INSERT_CHUNK) {
        insert_edges(rows, chunk, &mut written)?;
    }
    let mut recorded = Vec::new();
    for predicate in text_in_chunks("files", "path", input_files) {
        let indexed = rows
            .query_projected("files", &["path"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        recorded.extend(indexed.into_iter().filter_map(|row| row.get("path").cloned()));
    }
    let inputs = recorded.len();
    Store::replace_synthesis_inputs(rows, scope, recorded)?;
    Ok(SynthesisReplaceReport {
        removed_edges,
        inserted_edges: written.edges,
        duplicate_edges: written.duplicate_edges,
        inputs,
    })
}

fn scoped_edges(rows: &dyn RowStore, paths: &[&str]) -> Result<Vec<StorageRow>, StoreError> {
    let mut nodes = Vec::new();
    for predicate in text_in_chunks("nodes", "file_path", paths) {
        nodes.extend(rows.query_projected("nodes", &["id"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?);
    }
    let ids: Vec<&str> = nodes.iter().filter_map(|row| match row.get("id") {
        Some(TypedValue::Text(id)) => Some(id.as_str()),
        _ => None,
    }).collect();
    let mut edges = Vec::new();
    for endpoint in ["source", "target"] {
        for predicate in text_in_chunks("edges", endpoint, &ids) {
            let found = rows.query_projected("edges", COLUMNS, Some(&predicate), &[], None, None)
                .map_err(StoreError::Kit)?;
            edges.extend(found.into_iter().filter(|row| {
                matches!(row.get("metadata"), Some(TypedValue::Text(text)) if is_synthesized(text))
            }));
        }
    }
    Ok(edges)
}
