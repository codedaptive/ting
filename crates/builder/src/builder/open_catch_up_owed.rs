use ::index::SyncResult;
use ::store::IndexCompletion;

pub(super) fn open_catch_up_owed(
    synced: Option<&SyncResult>,
    stack: Option<IndexCompletion>,
) -> bool {
    let brought_up = synced.is_some_and(|result| result.success && !result.cancelled);
    !(brought_up && stack == Some(IndexCompletion::Complete))
}
