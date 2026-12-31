use std::path::Path;

use super::open_own_layer_with::open_own_layer_with;
use super::open_own_view_pinned::open_own_view_pinned;
use super::own_view_with_root_graph::OwnViewWithRootGraph;
use ::store::location::graph_file_path;
use ::store::{Store, StoreError};

pub fn open_own_view_with_root_graph(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Option<Result<OwnViewWithRootGraph, StoreError>> {
    open_own_layer_with(state_dir, root, folder, |registry, vcs| {
        let opened = open_own_view_pinned(state_dir, registry, vcs, root, folder)?;
        Some(opened.and_then(|(view, (identity, branch))| {
            Ok(OwnViewWithRootGraph {
                root_graph: Box::new(Store::open_graph_reader(state_dir, &identity, &branch)?),
                root_graph_file: graph_file_path(state_dir, &identity),
                view,
            })
        }))
    })
}
