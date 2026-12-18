use ::builder::SyncAnswer;

#[derive(Debug, Clone, PartialEq)]
pub enum ProjectSyncReply {
    Building { queue_place: Option<u32> },
    Synced(SyncAnswer),
}
