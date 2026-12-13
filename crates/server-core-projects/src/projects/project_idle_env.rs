//! The environment variable that overrides the project idle timeout.

/// `CCTING_PROJECT_IDLE_TIMEOUT_MS`: milliseconds a project may go unused before it is closed; `0` never
/// closes one. The fork's variable under Ting's `CCTING_` prefix (server spec rule 0).
pub const PROJECT_IDLE_ENV: &str = "CCTING_PROJECT_IDLE_TIMEOUT_MS";
