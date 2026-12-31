use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::RegistryState;
use crate::location::{preparing_graph_file_path, search_index_file_path};

pub(super) fn named_files(dir: &Path, state: &RegistryState) -> HashSet<PathBuf> {
    let mut files = HashSet::new();
    for graph in &state.graphs {
        let preparing = preparing_graph_file_path(dir, graph.graph_id);
        files.insert(search_index_file_path(&preparing));
        files.insert(preparing);
        files.insert(graph.file.clone());
        files.insert(graph.search_index_file.clone());
        files.extend(graph.superseded_search_index_files.iter().cloned());
    }
    for layer in &state.own_layers {
        for generation in &layer.generations {
            files.insert(generation.file.clone());
            files.insert(generation.search_index_file.clone());
        }
    }
    files
}
