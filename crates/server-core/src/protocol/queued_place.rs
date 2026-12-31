#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueuedPlace {
    pub jobs_ahead: u32,
    pub cold_builds_ahead: u32,
}
