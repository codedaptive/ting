use persistence_kit::{SqliteShard, Storage};

use super::cold_shard_ddl::COLD_SHARD_DDL;
use crate::schema::COLD_WRITE_INDEXES;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::search::bump_counter::bump_counter;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;

impl Store {
    pub(in crate::database) fn merge_cold_shard<T>(
        &self,
        fill: impl FnOnce(&SqliteShard) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        if self.layer.is_some() {
            self.write_transaction(|rows| bump_counter(rows, CONTENT_REVISION_KEY).map(|_| ()))?;
        }
        let storage = self.storage();
        let shard_path = format!("{}.cold.shard", self.path.display());
        SqliteShard::remove_file(&shard_path);
        let write_result: Result<T, StoreError> = (|| {
            let shard = SqliteShard::create(&shard_path, storage.configuration())
                .map_err(StoreError::Kit)?;
            shard.exec(COLD_SHARD_DDL).map_err(StoreError::Kit)?;
            let result = fill(&shard)?;
            shard.close().map_err(StoreError::Kit)?;

            let copy_sql = [
                "INSERT OR REPLACE INTO nodes \
                 (id, kind, name, name_lower, qualified_name, file_path, language, \
                  start_line, end_line, start_column, end_column, docstring, signature, \
                  visibility, is_exported, is_async, is_static, is_abstract, decorators, \
                  type_parameters, return_type, updated_at, row_id) \
                 SELECT id, kind, name, name_lower, qualified_name, file_path, language, \
                  start_line, end_line, start_column, end_column, docstring, signature, \
                  visibility, is_exported, is_async, is_static, is_abstract, decorators, \
                  type_parameters, return_type, updated_at, row_id \
                 FROM shard.nodes ORDER BY row_id"
                    .to_string(),
                "INSERT OR IGNORE INTO name_segment_vocab (segment, name) \
                 SELECT segment, name FROM shard.name_segment_vocab ORDER BY segment, name"
                    .to_string(),
                "INSERT OR IGNORE INTO edges \
                 (source, target, kind, metadata, line, col, provenance) \
                 SELECT source, target, kind, metadata, line, col, provenance \
                 FROM shard.edges"
                    .to_string(),
                "INSERT INTO unresolved_refs \
                 (from_node_id, reference_name, reference_kind, line, col, candidates, \
                  file_path, language, status, name_tail, member_tail, module_parked, copy_ordinal) \
                 SELECT from_node_id, reference_name, reference_kind, line, col, candidates, \
                  file_path, language, status, name_tail, member_tail, module_parked, copy_ordinal \
                 FROM shard.unresolved_refs ORDER BY rowid"
                    .to_string(),
                "INSERT OR REPLACE INTO files \
                 (path, content_hash, language, size, modified_at, indexed_at, \
                  node_count, errors, generated, test_level) \
                 SELECT path, content_hash, language, size, modified_at, indexed_at, \
                  node_count, errors, generated, test_level \
                 FROM shard.files ORDER BY path"
                    .to_string(),
            ];

            storage
                .with_indices_dropped(&COLD_WRITE_INDEXES, &mut || {
                    storage.merge_shard(&shard_path, &copy_sql)
                })
                .map_err(StoreError::Kit)?;
            Ok(result)
        })();
        SqliteShard::remove_file(&shard_path);
        let result = write_result?;
        self.write_transaction(|rows| {
            bump_counter(rows, CONTENT_REVISION_KEY)?;
            Ok(())
        })?;
        Ok(result)
    }
}
