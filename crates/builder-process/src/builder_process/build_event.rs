use ::index::IndexProgress;

#[derive(Debug, Clone, PartialEq)]
pub enum BuildEvent {
    Progress(IndexProgress),
    Queued { jobs_ahead: u32 },
}
