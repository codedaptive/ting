#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerEntry {
    pub folder: String,
    pub revision: Option<String>,
    pub generation: Option<u64>,
    pub graph: Option<String>,
}
