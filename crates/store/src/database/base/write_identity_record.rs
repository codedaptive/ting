use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Null, Text};

use super::own_text::own_text;
use super::read_identity::read_identity;
use super::recorded_text::recorded_text;
use super::write_layers_below::write_layers_below;
use super::StoreError;
use crate::identity::{graph_identity, IdentityRecord, RecordedIdentity};
use crate::row::RowError;
use crate::schema::STORE_SCHEMA_VERSION;

pub(in crate::database) fn write_identity_record(
    rows: &dyn RowStore,
    path: &Path,
    record: &IdentityRecord,
) -> Result<(), StoreError> {
    let incompatible = |previous, found| StoreError::IncompatibleStore {
        path: path.to_owned(),
        expected: recorded_text(previous),
        found: Some(found),
    };
    match record {
        IdentityRecord::Graph(fields) => {
            if fields.store_format != STORE_SCHEMA_VERSION {
                return Err(StoreError::SchemaVersion {
                    found: fields.store_format,
                    expected: STORE_SCHEMA_VERSION,
                });
            }
            let identity = graph_identity(fields);
            match read_identity(rows, path)? {
                Some(RecordedIdentity::Graph { identity: old, .. }) if old == identity => {
                    return Ok(());
                }
                Some(previous) => return Err(incompatible(previous, identity)),
                None => {}
            }
            let values = BTreeMap::from([
                ("identity".into(), Text(identity)),
                ("store_format".into(), Int(fields.store_format.into())),
                ("extraction_version".into(), Int(fields.extraction_version.into())),
                ("repository".into(), Text(fields.repository.clone())),
                ("commit".into(), Text(fields.commit.clone())),
                ("scope_digest".into(), Text(fields.scope_digest.clone())),
                ("parent_identity".into(), fields.parent.clone().map_or(Null, Text)),
                ("outside_inputs_digest".into(), Text(fields.outside_inputs_digest.clone())),
            ]);
            rows.insert("graph_identity", values).map_err(StoreError::Kit)?;
        }
        IdentityRecord::Own { generation, inputs, layers_below } => {
            match read_identity(rows, path)? {
                Some(RecordedIdentity::Own { generation: old, .. }) if old == *generation => {}
                Some(previous) => return Err(incompatible(previous, own_text(generation))),
                None => {}
            }
            let sparse = match &inputs.sparse_membership {
                None => Null,
                Some(paths) => Text(serde_json::to_string(paths).map_err(|error| {
                    StoreError::Row(RowError::Unencodable {
                        column: "sparse_membership",
                        reason: error.to_string(),
                    })
                })?),
            };
            let values = BTreeMap::from([
                ("folder".into(), Text(generation.folder.clone())),
                ("index_folder".into(), Text(generation.index_folder.clone())),
                ("generation".into(), Int(i64::from_ne_bytes(generation.generation.to_ne_bytes()))),
                ("scope_digest".into(), Text(inputs.scope_digest.clone())),
                ("outside_inputs_digest".into(), Text(inputs.outside_inputs_digest.clone())),
                ("sparse_membership".into(), sparse),
            ]);
            rows.upsert(
                "own_generation",
                values,
                &["folder".into(), "index_folder".into(), "generation".into()],
            )
            .map_err(StoreError::Kit)?;
            write_layers_below(rows, layers_below)?;
        }
    }
    Ok(())
}
