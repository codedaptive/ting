//! `Store::pending_references_in_files_after`: the next batch of pending references in a set of files.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::ascending::ascending;
use crate::database::query::prerequisite_kinds_term::prerequisite_kinds_term;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::unresolved_reference_from_row;

/// The most file names one query binds: the fork's chunk size (`src/db/queries.ts:48`), the one its
/// `getUnresolvedReferencesByFiles` chunks file paths by.
const FILE_CHUNK: usize = 500;

impl Store {
    /// The rows of `pending_references_after` restricted to `file_path IN files`: at most `limit` pending references
    /// with a row id above `after`, in row id order across every chunk of `files`, each with its `row_id`. Each
    /// chunk's query filters on status, file path and id; the planner seeks `idx_unresolved_file_path` per file, or
    /// `idx_unresolved_pending_id`, which can scan every pending row per chunk. No files give no rows; a repeated file
    /// name counts once.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::pending_references_in_files_after(layer, files, after, limit, prerequisites);
        }
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let mut unique: Vec<&str> = files.iter().map(String::as_str).collect();
        unique.sort_unstable();
        unique.dedup();
        let order = ascending("unresolved_refs", &["id"]);
        let rows = self.rows();
        let rows = rows.as_ref();
        let mut found = Vec::new();
        for chunk in unique.chunks(FILE_CHUNK) {
            let paths = chunk.iter().map(|f| TypedValue::Text(f.to_string())).collect();
            let mut terms = vec![
                text_eq("unresolved_refs", "status", "pending"),
                StoragePredicate::In(Column::new("unresolved_refs", "file_path"), paths),
                StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
            ];
            terms.extend(prerequisite_kinds_term(prerequisites));
            let predicate = StoragePredicate::And(terms);
            found.extend(query_mapped(
                rows,
                "unresolved_refs",
                Some(&predicate),
                &order,
                Some(limit),
                unresolved_reference_from_row,
            )?);
        }
        // Each chunk is in id order on its own; merging them keeps the keyset order across chunks.
        found.sort_by_key(|r| r.row_id);
        found.truncate(limit);
        Ok(found)
    }
}
