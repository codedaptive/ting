//! Test-only: a `ProjectBuilder` that records requests and supplies configured answers.

use super::ProjectEnsureOutcome;
use ::builder::BuilderFreshness;
use std::sync::Mutex;

#[derive(Default)]
pub struct RecordingBuilder {
    pub queue_reads: Mutex<Vec<(std::path::PathBuf, Option<String>, bool)>>,
    pub asked: Mutex<Vec<String>>,
    pub outcome: Mutex<ProjectEnsureOutcome>,
    pub fresh: Mutex<Option<BuilderFreshness>>,
}
