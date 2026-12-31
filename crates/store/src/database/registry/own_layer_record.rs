use super::{OwnLayerKey, GenerationRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnLayerRecord {
    pub key: OwnLayerKey,
    pub current_generation: Option<u64>,
    pub generations: Vec<GenerationRecord>,
    pub last_used_at: Option<i64>,
    pub unreferenced_since: Option<i64>,
}
