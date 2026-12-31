//! `CatchUpOutcome`: what a `catchUpLayer` request answered (Ting's own: the fork at pin 4fdda779 has no such
//! request).

use serde::{Deserialize, Serialize};

/// The answer to a bounded wait for a catch-up of a held root, written as `{ "kind": ... }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CatchUpOutcome {
    /// `{"kind":"caughtUp"}`: the catch-up job finished ok within the bound.
    CaughtUp,
    /// `{"kind":"timedOut"}`: the bound passed before the catch-up finished: it was still queued or running
    /// (including its retries after another writer's lock), or the hold was still opening; the catch-up keeps
    /// going, so a later call answers.
    TimedOut,
}
