use super::InitAnswer;
use ::watch_sync::WatchSyncError;

pub(super) enum SiblingInit {
    NoSource,
    Answered(Result<InitAnswer, WatchSyncError>),
    SeedFailed,
}
