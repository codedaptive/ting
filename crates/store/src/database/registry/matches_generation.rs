use super::OwnLayerKey;
use crate::database::base::same_folder::same_folder;
use crate::identity::RecordedIdentity;

pub(super) fn matches_generation(record: &RecordedIdentity, key: &OwnLayerKey, number: u64) -> bool {
    matches!(record, RecordedIdentity::Own { generation, .. }
        if generation.generation == number && generation.index_folder == key.index_folder
            && same_folder(&generation.folder, &key.folder))
}
