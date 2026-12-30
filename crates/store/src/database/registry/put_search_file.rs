use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use crate::StoreError;

pub(super) fn put_search_file(
    rows: &dyn RowStore, graph_id: i64, generation: i64, file: &Path, current: bool,
) -> Result<(), StoreError> {
    rows.insert("registry_graph_search_files", BTreeMap::from([
        ("graph_id".into(), Int(graph_id)),
        ("generation".into(), Int(generation)),
        ("file".into(), Text(file.display().to_string())),
        ("current".into(), Int(i64::from(current))),
    ])).map_err(StoreError::Kit)?;
    Ok(())
}
