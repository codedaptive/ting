//! What the launcher's replace step found.

/// The outcome of `replace_older_server`: `Stopped` (an older server was stopped; the way is clear to start one
/// from this install), `NoServer` (none holds the state dir) or `Kept` (one does: not older, not proven, or
/// still shutting down).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OlderServer {
    Stopped,
    NoServer,
    Kept,
}
