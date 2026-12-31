use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use persistence_kit::TypedValue::Int;
use persistence_kit::{RowStore, StoragePredicate};

use super::id_eq::id_eq;
use super::put_search_file::put_search_file;
use super::StoreState;
use crate::database::query::query_mapped::query_mapped;
use crate::location::search_generation_path;
use crate::row::read::{integer, text};
use crate::StoreError;

pub(super) fn switch_search_rows(
    rows: &dyn RowStore, graph_id: i64, file: &Path,
) -> Result<i64, StoreError> {
    let graphs = "registry_graphs";
    let graph = query_mapped(rows, graphs, Some(&id_eq(graphs, "graph_id", graph_id)), &[], None, |row| {
        Ok((StoreState::parse(&text(row, "state")?)?, PathBuf::from(text(row, "file")?),
            PathBuf::from(text(row, "search_index_file")?)))
    })?.pop();
    let Some((StoreState::Published, graph_file, first_search_file)) = graph else {
        return Err(StoreError::NotInRegistry { what: format!("published graph {graph_id}") });
    };
    let table = "registry_graph_search_files";
    let of_graph = id_eq(table, "graph_id", graph_id);
    let newest = query_mapped(rows, table, Some(&of_graph), &[], None,
        |row| integer::<i64, _>(row, "generation"))?.into_iter().max();
    let next = newest.map_or(1, |generation| generation + 1);
    let expected = search_generation_path(&graph_file, next);
    if file != expected {
        return Err(StoreError::Unreadable {
            path: file.to_owned(),
            reason: format!(
                "not the next search index file of graph {graph_id}: {}", expected.display()
            ),
        });
    }
    if !file.is_file() {
        return Err(StoreError::NoIndex { path: file.to_owned() });
    }
    if newest.is_none() {
        put_search_file(rows, graph_id, 0, &first_search_file, false)?;
    } else {
        let current = StoragePredicate::And(vec![of_graph, id_eq(table, "current", 1)]);
        let superseded = BTreeMap::from([("current".into(), Int(0))]);
        rows.update(table, superseded, &current).map_err(StoreError::Kit)?;
    }
    put_search_file(rows, graph_id, next, file, true)?;
    Ok(next)
}
