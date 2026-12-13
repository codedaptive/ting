use serde::{Deserialize, Serialize};

/// `ready`: the root has its own index, which the builder holds (its writable open was waited for at most the open
/// wait, so it may still be queued, or another live process writes the root); `building`: its cold build is queued
/// or running, here or in another process; `none`: nothing to serve, with optional notes for the caller. `ready` also
/// answers a worktree just seeded from a sibling worktree and now held: there is no `seeded` kind (the fork's
/// server reads `seeded` as `ready`, client.ts:471). `building` also answers a seed still queued or running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnsureOutcome {
    Ready {
        root: String,
    },
    Building {
        root: String,
    },
    /// The fork's `{ kind: 'none', worktree?, unbuilt? }`; absent notes are omitted on the wire.
    #[serde(rename = "none")]
    NoIndex {
        /// A git worktree a later call may still give an index: set when its seed from a sibling worktree failed, or
        /// when its cold build failed or the admission refused it and the worktree had no abandoned index.
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        /// A directory whose build failed, or whose root was refused when an admission policy gives a reason; not a
        /// plain root now inside git (a bare `none`).
        #[serde(skip_serializing_if = "Option::is_none")]
        unbuilt: Option<UnbuiltDirectory>,
    },
}

/// A directory whose build failed or whose root was refused, except a plain root now inside git (a bare `none`).
/// The fork carries the refusal as free text, not a
/// closed set of reasons; failed builds have no `unsafe` field. This type does not decide whether to refuse a root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnbuiltDirectory {
    pub root: String,
    /// Why the root was refused (for example, `your home directory`); absent when its build failed.
    #[serde(rename = "unsafe", skip_serializing_if = "Option::is_none")]
    pub unsafe_reason: Option<String>,
}

/// The answer to an explicit seed of a worktree from its nearest indexed sibling worktree, written as
/// `{ "kind": ... }` with the variant's fields beside it. A seed never falls back to a cold build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SeedOutcome {
    /// `{"kind":"seeded","root"}`: the worktree `root` now has an index copied from a sibling worktree.
    Seeded { root: String },
    /// `{"kind":"alreadyIndexed","root"}`: `root` has an index with its store schema, a cut-short one included,
    /// its own or one another process or build gave it meanwhile; nothing was copied by this request.
    AlreadyIndexed { root: String },
    /// `{"kind":"noSibling"}`: nothing to copy: the path is not a folder, the folder is outside git, no sibling
    /// worktree has an index that may be seeded from, or the copy-in path does not apply to it.
    NoSibling,
    /// `{"kind":"failed","message"}`: the seed could not be made, and `message` says why.
    Failed { message: String },
}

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

/// The CLI's own refusal for a root whose rebuild lock is taken: the builder answers a `seedWorktree`, `init` or
/// `removeIndex` with it when another process is rebuilding that root.
pub const REBUILD_IN_PROGRESS_MESSAGE: &str = "Another index rebuild is already in progress.";
