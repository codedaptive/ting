//! Test-only: a `ProjectBuilder` that records requests and supplies configured answers.

use super::ProjectEnsureOutcome;
use ::builder::BuilderFreshness;
use std::sync::Mutex;

/// Every request in order, as `ensure <project_path> <anchor_root>`, `ensure <project_path> <anchor_root> in <folder>`
/// (a named folder's `ensure_in`), `release <root>` and `stop`.
#[derive(Default)]
pub struct RecordingBuilder {
    pub asked: Mutex<Vec<String>>,
    pub outcome: Mutex<ProjectEnsureOutcome>,
    pub fresh: Mutex<Option<BuilderFreshness>>,
}
