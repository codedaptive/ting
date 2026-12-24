use crate::database::base::store_file_record::StoreFileRecord;
use crate::identity::RecordedIdentity;
use crate::IndexCompletion;

pub(super) fn finished(
    record: &StoreFileRecord, matches: impl FnOnce(&RecordedIdentity) -> bool,
) -> bool {
    record.completion == IndexCompletion::Complete
        && record.recorded.as_ref().is_some_and(matches)
        && record.layers_below.iter().zip(1_u32..).all(|(layer, depth)| layer.depth == depth)
}
