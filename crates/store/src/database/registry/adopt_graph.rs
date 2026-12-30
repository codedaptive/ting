use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::TypedValue::{Int, Null, Text};

use super::adopt_search_files::adopt_search_files;
use super::next_id::next_id;
use super::record_time::record_time;
use super::{Registry, StoreRef, StoreState};
use crate::database::base::read_store_file::read_store_file;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::identity::{graph_identity, RecordedIdentity};
use crate::location::{graph_file_path, search_index_file_path};
use crate::row::read::integer;
use crate::StoreError;

impl Registry {
    pub fn adopt_graph(&self, file: &Path, now: i64) -> Result<i64, StoreError> {
        let incompatible = |found| StoreError::IncompatibleStore {
            path: file.to_owned(),
            expected: file.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default(),
            found,
        };
        let record = match read_store_file(file) {
            Ok(record) => record,
            Err(error @ StoreError::NoIndex { .. }) => return Err(error),
            Err(StoreError::IncompatibleStore { found, .. }) => return Err(incompatible(found)),
            Err(_) => return Err(incompatible(None)),
        };
        let Some(RecordedIdentity::Graph { identity, fields }) = record.recorded else {
            return Err(incompatible(None));
        };
        if graph_identity(&fields) != identity || graph_file_path(&self.state_dir, &identity) != file {
            return Err(incompatible(Some(identity)));
        }
        self.transaction(|rows| {
            let table = "registry_graphs";
            let predicate = text_eq(table, "identity", &identity);
            let existing = query_mapped(rows, table, Some(&predicate), &[], Some(1),
                |row| integer(row, "graph_id"))?.pop();
            if let Some(id) = existing {
                record_time(rows, &StoreRef::Graph(id), "last_used_at", Int(now))?;
                return Ok(id);
            }
            let id = next_id(rows, "graph")?;
            let values = BTreeMap::from([
                ("graph_id".into(), Int(id)),
                ("identity".into(), Text(identity)),
                ("repository".into(), Text(fields.repository)),
                ("commit_id".into(), Text(fields.commit)),
                ("parent".into(), fields.parent.map_or(Null, Text)),
                ("scope_digest".into(), Text(fields.scope_digest)),
                ("file".into(), Text(file.display().to_string())),
                ("search_index_file".into(), Text(search_index_file_path(file).display().to_string())),
                ("state".into(), Text(StoreState::Published.as_str().into())),
                ("last_used_at".into(), Int(now)),
            ]);
            rows.insert(table, values).map_err(StoreError::Kit)?;
            adopt_search_files(rows, id, file)?;
            Ok(id)
        })
    }
}
