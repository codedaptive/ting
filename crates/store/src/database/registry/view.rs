use std::path::PathBuf;

use super::{OwnLayerKey, ViewGraph};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub view_id: i64,
    pub key: OwnLayerKey,
    pub generation: u64,
    pub file: PathBuf,
    pub search_index_file: PathBuf,
    pub graphs: Vec<ViewGraph>,
}
