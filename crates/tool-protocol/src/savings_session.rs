//! A tool can credit files and report an answer through the current session.

use std::path::Path;

/// One session's tokens-saved state, lent to a tool through `SessionCall::savings`. A `SessionCall` whose
/// `savings` is `None` reaches no session state.
pub trait SavingsSession: Send + Sync {
    /// Whether a session key (`CODETEAM_SESSION`, or the `Ccting-Session` header over HTTP) is present and safe
    /// (no `/`, `\`, `:`, NUL or `..`); the per-session credit is kept under it (server spec rule 25).
    fn counts(&self) -> bool;
    /// Whether the tokens-saved line prints (rule 27).
    fn line_on(&self) -> bool;
    /// Takes (index-relative path, SHA-256 hex of the content) in the answer's rank order, capped at 8 by the
    /// caller; returns the paths newly credited this session and marks them credited, so the same path at the same
    /// hash credits nothing again (rule 25).
    fn credit(&self, files: &[(String, String)]) -> Vec<String>;
    /// The caller reports every answer; the server decides what to write (rule 28).
    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64);
}
