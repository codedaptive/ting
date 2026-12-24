use std::path::Path;

use persistence_kit::RowStore;

use super::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::identity::{GraphIdentityFields, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
use crate::row::read::{integer, optional_text, text};
use crate::row::RowError;

pub(in crate::database) fn read_identity(
    rows: &dyn RowStore,
    path: &Path,
) -> Result<Option<RecordedIdentity>, StoreError> {
    let mut records = query_mapped(rows, "graph_identity", None, &[], Some(2), |row| {
        Ok(RecordedIdentity::Graph {
            identity: text(row, "identity")?,
            fields: GraphIdentityFields {
                store_format: integer(row, "store_format")?,
                extraction_version: integer(row, "extraction_version")?,
                repository: text(row, "repository")?,
                commit: text(row, "commit")?,
                scope_digest: text(row, "scope_digest")?,
                parent: optional_text(row, "parent_identity")?,
                outside_inputs_digest: text(row, "outside_inputs_digest")?,
            },
        })
    })?;
    records.extend(query_mapped(rows, "own_generation", None, &[], Some(2), |row| {
        let generation: i64 = integer(row, "generation")?;
        Ok(RecordedIdentity::Own {
            generation: OwnGeneration {
                folder: text(row, "folder")?,
                index_folder: text(row, "index_folder")?,
                generation: u64::from_ne_bytes(generation.to_ne_bytes()),
            },
            inputs: OwnGenerationInputs {
                scope_digest: text(row, "scope_digest")?,
                outside_inputs_digest: text(row, "outside_inputs_digest")?,
                sparse_membership: optional_text(row, "sparse_membership")?
                    .map(parse_membership)
                    .transpose()?,
            },
        })
    })?);
    if records.len() > 1 {
        return Err(StoreError::IncompatibleStore {
            path: path.to_owned(),
            expected: path.display().to_string(),
            found: Some("multiple identities".into()),
        });
    }
    Ok(records.pop())
}

pub(super) fn parse_membership(value: String) -> Result<Vec<String>, RowError> {
    serde_json::from_str(&value).map_err(|_| RowError::UnknownValue {
        column: "sparse_membership",
        value,
    })
}
