use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use crate::StoreError;

pub(super) fn put_branch(rows: &dyn RowStore, graph_id: i64, branch: &str) -> Result<(), StoreError> {
    rows.upsert("registry_graph_branches", BTreeMap::from([
        ("graph_id".into(), Int(graph_id)),
        ("branch".into(), Text(branch.into())),
    ]), &["graph_id".into(), "branch".into()]).map_err(StoreError::Kit)?;
    Ok(())
}
