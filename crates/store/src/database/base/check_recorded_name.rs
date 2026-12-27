use std::path::Path;

use super::own_text::own_text;
use super::recorded_text::recorded_text;
use super::StoreError;
use crate::identity::{graph_identity, OwnGeneration, RecordedIdentity};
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
            if same_own(own, generation) => return Ok(()),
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

fn same_own(a: &OwnGeneration, b: &OwnGeneration) -> bool {
    use shared::sensitive_path::strip_win32_namespace_prefix;

    a.generation == b.generation
        && a.index_folder == b.index_folder
        && strip_win32_namespace_prefix(Path::new(&a.folder)).as_os_str()
            == strip_win32_namespace_prefix(Path::new(&b.folder)).as_os_str()
}
