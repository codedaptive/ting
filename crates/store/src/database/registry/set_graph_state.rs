use std::collections::BTreeMap;

use persistence_kit::TypedValue::Text;

use super::graph_holder::graph_holder;
use super::graph_identity::graph_identity;
use super::id_eq::id_eq;
use super::{Registry, StoreState};
use crate::location::{graph_file_path, registry_file_path, search_index_file_path};
use crate::StoreError;

impl Registry {
    pub fn set_graph_state(
        &self, graph_id: i64, state: StoreState, identity: Option<&str>,
    ) -> Result<(), StoreError> {
        self.transaction(|rows| {
            let recorded = graph_identity(rows, graph_id)?;
            if state == StoreState::Retiring {
                if let Some(job_id) = graph_holder(rows, graph_id, None)? {
                    return Err(StoreError::HeldByJob { graph_id, job_id });
                }
            }
            let mut values = BTreeMap::from([("state".into(), Text(state.as_str().into()))]);
            if let Some(id) = identity {
                if let Some(expected) = recorded.filter(|old| old != id) {
                    return Err(StoreError::IncompatibleStore {
                        path: registry_file_path(&self.state_dir), expected, found: Some(id.into()),
                    });
                }
                let file = graph_file_path(&self.state_dir, id);
                values.insert("identity".into(), Text(id.into()));
                values.insert("file".into(), Text(file.display().to_string()));
                values.insert("search_index_file".into(), Text(search_index_file_path(&file).display().to_string()));
            }
            let table = "registry_graphs";
            rows.update(table, values, &id_eq(table, "graph_id", graph_id)).map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
