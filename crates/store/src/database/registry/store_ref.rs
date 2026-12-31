use super::OwnLayerKey;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreRef {
    Graph(i64),
    OwnLayer(OwnLayerKey),
}
