use std::path::Path;

use super::own_text::own_text;
use super::recorded_text::recorded_text;
use super::StoreError;
use crate::identity::{graph_identity, RecordedIdentity};
use crate::location::IdentityName;

pub(in crate::database) fn check_recorded_name(
    record: Option<RecordedIdentity>,
    path: &Path,
    name: &IdentityName,
) -> Result<(), StoreError> {
    match (name, &record) {
        (IdentityName::Graph(id), Some(RecordedIdentity::Graph { identity, fields }))
            if identity == id && graph_identity(fields) == *id => return Ok(()),
        (IdentityName::Own(own), Some(RecordedIdentity::Own { generation, .. }))
            if own == generation => return Ok(()),
        _ => {}
    }
    Err(StoreError::IncompatibleStore {
        path: path.to_owned(),
        expected: match name {
            IdentityName::Graph(id) => id.clone(),
            IdentityName::Own(own) => own_text(own),
        },
        found: record.map(recorded_text),
    })
}
