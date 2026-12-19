use persistence_kit::{SqliteShard, TypedValue};
use ::shared::UnresolvedReference;
use super::COLD_SHARD_CHUNK;
use crate::database::base::store_error::StoreError;
use crate::row::{unresolved_reference_to_columns, typed_value};
use crate::reference_tail::member_tail;
use crate::database::writes::parked_tail::parked_tail;

const REF_COLS: [&str; 13] = [
    "from_node_id",
    "reference_name",
    "reference_kind",
    "line",
    "col",
    "candidates",
    "file_path",
    "language",
    "status",
    "name_tail",
    "member_tail",
    "module_parked",
    "copy_ordinal",
];

pub(in crate::database) fn write_cold_references(
    shard: &SqliteShard,
    failed_refs: &[UnresolvedReference],
) -> Result<usize, StoreError> {
    let mut chunk_rows: Vec<Vec<TypedValue>> = Vec::with_capacity(COLD_SHARD_CHUNK);
    for chunk in failed_refs.chunks(COLD_SHARD_CHUNK) {
        chunk_rows.clear();
        for r in chunk {
            let cols = unresolved_reference_to_columns(r).map_err(StoreError::Row)?;
            let (tail, parked) = parked_tail(&r.reference_name, r.reference_kind);
            let mut row: Vec<TypedValue> = Vec::with_capacity(REF_COLS.len());
            for (_, v) in cols {
                row.push(typed_value(v));
            }
            row.push(TypedValue::Text("failed".to_string()));
            row.push(TypedValue::Text(tail));
            row.push(TypedValue::Text(member_tail(&r.reference_name).to_string()));
            row.push(TypedValue::Int(parked));
            row.push(TypedValue::Null);
            chunk_rows.push(row);
        }
        shard
            .insert("unresolved_refs", &REF_COLS, &chunk_rows)
            .map_err(StoreError::Kit)?;
    }
    Ok(failed_refs.len())
}
