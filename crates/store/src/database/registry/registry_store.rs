use super::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryStore {
    Graph(i64),
    Generation { key: OwnLayerKey, generation: u64 },
}
