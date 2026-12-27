use super::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeasedStore {
    Graph(String),
    Generation { key: OwnLayerKey, generation: u64 },
}
