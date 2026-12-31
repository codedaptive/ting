use ::index::SyncResult;
use ::store::Store;

pub(super) enum OwnGenerationOpened {
    Opened(Store, Option<SyncResult>),
    Waiting,
}
