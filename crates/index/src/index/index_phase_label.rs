//! `IndexPhase::label`: the plain progress line for a phase.

use super::index_phase::IndexPhase;

impl IndexPhase {
    /// The fork's plain progress line for this phase: its `PHASE_NAMES` text (fork 4fdda779
    /// `src/ui/shimmer-progress.ts:6-12`) with `...` appended. `None` for Storing: Ting reports Storing on each
    /// batch flush, and the fork's cold build prints no storing line.
    pub fn label(self) -> Option<&'static str> {
        match self {
            IndexPhase::Scanning => Some("Scanning files..."),
            IndexPhase::Parsing => Some("Parsing code..."),
            IndexPhase::Storing => None,
            IndexPhase::Resolving => Some("Resolving refs..."),
            IndexPhase::Linking => Some("Linking dynamic dispatch..."),
        }
    }
}
