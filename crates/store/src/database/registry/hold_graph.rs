use std::collections::BTreeMap;

use persistence_kit::TypedValue::Int;

use super::id_eq::id_eq;
use super::Registry;
use crate::database::query::query_mapped::query_mapped;
use crate::StoreError;

impl Registry {
    pub fn hold_graph(&self, job_id: i64, graph_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| {
            for (table, column, id, kind) in [
                ("registry_jobs", "job_id", job_id, "job"),
                ("registry_graphs", "graph_id", graph_id, "graph"),
            ] {
                let predicate = id_eq(table, column, id);
                if query_mapped(rows, table, Some(&predicate), &[], Some(1), |_| Ok(()))?.is_empty() {
                    return Err(StoreError::NotInRegistry { what: format!("{kind} {id}") });
                }
            }
            rows.upsert(
                "registry_job_graphs",
                BTreeMap::from([("job_id".into(), Int(job_id)), ("graph_id".into(), Int(graph_id))]),
                &["job_id".into(), "graph_id".into()],
            ).map_err(StoreError::Kit)?;
            Ok(())
        })
    }
}
