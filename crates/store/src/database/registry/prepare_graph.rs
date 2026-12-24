use std::collections::BTreeMap;
use std::path::PathBuf;

use persistence_kit::TypedValue::{Int, Null, Text};

use super::next_id::next_id;
use super::put_branch::put_branch;
use super::{PreparingGraph, Registry, StoreState};
use crate::location::{preparing_graph_file_path, search_index_file_path};
use crate::StoreError;

impl Registry {
    pub fn prepare_graph(&self, graph: &PreparingGraph) -> Result<(i64, PathBuf), StoreError> {
        self.transaction(|rows| {
            let id = next_id(rows, "graph")?;
            let file = preparing_graph_file_path(&self.state_dir, id);
            let values = BTreeMap::from([
                ("graph_id".into(), Int(id)),
                ("repository".into(), Text(graph.repository.clone())),
                ("commit_id".into(), Text(graph.commit.clone())),
                ("parent".into(), graph.parent.clone().map_or(Null, Text)),
                ("scope_digest".into(), Text(graph.scope_digest.clone())),
                ("file".into(), Text(file.display().to_string())),
                ("search_index_file".into(), Text(search_index_file_path(&file).display().to_string())),
                ("state".into(), Text(StoreState::Preparing.as_str().into())),
            ]);
            rows.insert("registry_graphs", values).map_err(StoreError::Kit)?;
            put_branch(rows, id, &graph.branch)?;
            Ok((id, file))
        })
    }
}
