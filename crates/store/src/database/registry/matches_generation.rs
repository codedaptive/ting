use super::OwnLayerKey;
use crate::identity::RecordedIdentity;

pub(super) fn matches_generation(record: &RecordedIdentity, key: &OwnLayerKey, number: u64) -> bool {
    matches!(record, RecordedIdentity::Own { generation, .. }
        if generation.generation == number && generation.folder == key.folder
            && generation.index_folder == key.index_folder)
}
