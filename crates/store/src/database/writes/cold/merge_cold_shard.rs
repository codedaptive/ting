use persistence_kit::{SqliteShard, Storage};

use super::bump_counters_sql::bump_counters_sql;
use super::cold_shard_ddl::COLD_SHARD_DDL;
use super::content_epoch_sql::content_epoch_sql;
use crate::schema::COLD_WRITE_INDEXES;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::revision_key::REVISION_KEY;
use crate::location::COLD_SHARD_SUFFIX;

impl Store {
    pub(in crate::database) fn merge_cold_shard<T>(
        &self,
        fill: impl FnOnce(&SqliteShard) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let storage = self.storage();
        let shard_path = format!("{}{COLD_SHARD_SUFFIX}", self.path.display());
        SqliteShard::remove_file(&shard_path);
        let write_result: Result<T, StoreError> = (|| {
            let shard = SqliteShard::create(&shard_path, storage.configuration())
                .map_err(StoreError::Kit)?;
            shard.exec(COLD_SHARD_DDL).map_err(StoreError::Kit)?;
            let result = fill(&shard)?;
            shard.close().map_err(StoreError::Kit)?;

            let copies = [
                "INSERT OR REPLACE INTO nodes \
                 (id, kind, name, name_lower, qualified_name, file_path, language, \
                  start_line, end_line, start_column, end_column, docstring, signature, \
                  visibility, is_exported, is_async, is_static, is_abstract, decorators, \
                  type_parameters, return_type, updated_at, row_id) \
                 SELECT id, kind, name, name_lower, qualified_name, file_path, language, \
                  start_line, end_line, start_column, end_column, docstring, signature, \
                  visibility, is_exported, is_async, is_static, is_abstract, decorators, \
                  type_parameters, return_type, updated_at, row_id \
                 FROM shard.nodes ORDER BY row_id",
                "INSERT OR IGNORE INTO name_segment_vocab (segment, name) \
                 SELECT segment, name FROM shard.name_segment_vocab ORDER BY segment, name",
                "INSERT OR IGNORE INTO edges \
                 (source, target, kind, metadata, line, col, provenance, ref_name, ref_name_tail, ref_member_tail) \
                 SELECT source, target, kind, metadata, line, col, provenance, ref_name, ref_name_tail, ref_member_tail \
                 FROM shard.edges",
                "INSERT INTO unresolved_refs \
                 (from_node_id, reference_name, reference_kind, line, col, candidates, \
                  file_path, language, status, name_tail, member_tail, module_parked, copy_ordinal) \
                 SELECT from_node_id, reference_name, reference_kind, line, col, candidates, \
                  file_path, language, status, name_tail, member_tail, module_parked, copy_ordinal \
                 FROM shard.unresolved_refs ORDER BY rowid",
                "INSERT OR REPLACE INTO files \
                 (path, content_hash, language, size, modified_at, indexed_at, \
                  node_count, errors, generated, test_level) \
                 SELECT path, content_hash, language, size, modified_at, indexed_at, \
                  node_count, errors, generated, test_level \
                 FROM shard.files ORDER BY path",
            ];
            let mut copy_sql = vec![
                "DROP TABLE IF EXISTS temp.cold_merge_changes; \
                 CREATE TEMP TABLE cold_merge_changes (n INTEGER)"
                    .to_string(),
            ];
            copy_sql.extend(copies.map(|sql| {
                format!("{sql}; INSERT INTO temp.cold_merge_changes SELECT changes()")
            }));
            copy_sql.push(bump_counters_sql(
                &[CONTENT_REVISION_KEY, REVISION_KEY],
                "(SELECT total(n) FROM temp.cold_merge_changes) > 0",
            ));
            copy_sql.push(content_epoch_sql());
            copy_sql.push("DROP TABLE temp.cold_merge_changes".to_string());

            storage
                .with_indices_dropped(&COLD_WRITE_INDEXES, &mut || {
                    storage.merge_shard(&shard_path, &copy_sql)
                })
                .map_err(StoreError::Kit)?;
            Ok(result)
        })();
        SqliteShard::remove_file(&shard_path);
        write_result
    }
}
