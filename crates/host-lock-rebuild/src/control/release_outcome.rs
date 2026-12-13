//! What a release request found.

/// The outcome of `request_project_release`, as the fork's: `Released` (the server answered that it holds
/// nothing for the root), `NoServer` (nothing answered on any socket) or `Failed` (it answered something else,
/// an error, or nothing in time; the caller must not rebuild under a server that may still hold the index).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseOutcome {
    Released,
    NoServer,
    Failed,
}
