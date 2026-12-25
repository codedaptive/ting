use std::path::PathBuf;

use ::store::{LayeredStore, OverlayBase};

pub struct OwnViewWithRootGraph {
    pub view: LayeredStore,
    pub root_graph: Box<dyn OverlayBase>,
    pub root_graph_file: PathBuf,
}
