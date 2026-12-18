#[derive(Debug, PartialEq, Eq)]
pub(super) enum JobStart {
    AlreadyInitialized,
    Seeded,
    Handed(String),
}

impl JobStart {
    pub(super) fn releases_claim(explicit: bool, start: Option<&Self>) -> bool {
        !explicit && !matches!(start, Some(Self::Handed(_)))
    }
}

#[cfg(test)]
#[path = "job_start_tests.rs"]
mod tests;
