//! `IndexPhase`: which step of a cold build a progress report is about.

/// The steps of `index_repo`, in order (the fork's `IndexProgress.phase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum IndexPhase {
    /// Finding the files to index.
    Scanning,
    /// Reading and extracting files; `current` counts files handed to the writer.
    Parsing,
    /// Writing extracted files to the store; `current` counts files written.
    Storing,
    /// Resolving the stored references; `current` counts references tried.
    Resolving,
    /// Synthesizing callback edges after resolution (the fork's `linking`); `current` counts synthesis steps done,
    /// `total` is the step count.
    Linking,
}

impl IndexPhase {
    /// The fork's plain progress line for this phase: its `PHASE_NAMES` text (fork 4fdda779
    /// `src/ui/shimmer-progress.ts:6-12`) with `...` appended. `None` for Storing: Tessera reports Storing on each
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

    /// The fork's phase string for this phase (its `IndexProgress.phase`, fork 4fdda779), as verbose progress
    /// prints it: `scanning`, `parsing`, `storing`, `resolving` or `linking`.
    pub fn progress_name(self) -> &'static str {
        match self {
            IndexPhase::Scanning => "scanning",
            IndexPhase::Parsing => "parsing",
            IndexPhase::Storing => "storing",
            IndexPhase::Resolving => "resolving",
            IndexPhase::Linking => "linking",
        }
    }
}
