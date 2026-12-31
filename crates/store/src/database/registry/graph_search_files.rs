use std::collections::BTreeMap;
use std::path::PathBuf;

use persistence_kit::RowStore;

use super::grouped::grouped;
use super::ordered::ordered;
use crate::row::read::{integer, text};
use crate::StoreError;

pub(super) fn graph_search_files(
    rows: &dyn RowStore,
) -> Result<BTreeMap<i64, Vec<(i64, PathBuf, bool)>>, StoreError> {
    let files = ordered(rows, "registry_graph_search_files", &["graph_id", "generation"], |row| {
        Ok((
            integer::<i64, _>(row, "graph_id")?,
            (
                integer::<i64, _>(row, "generation")?,
                PathBuf::from(text(row, "file")?),
                integer::<i64, _>(row, "current")? == 1,
            ),
        ))
    })?;
    Ok(grouped(files))
}
