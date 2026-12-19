#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueuePlace {
    Queued { jobs_ahead: u32 },
    Running,
    NotQueued,
    OlderFormat,
}
