use ::builder::SyncAnswer;
use ::server_core::protocol::QueuedPlace;

#[derive(Debug, Clone, PartialEq)]
pub enum ProjectSyncReply {
    Building { queue_place: Option<QueuedPlace> },
    Synced(SyncAnswer),
}
