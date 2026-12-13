//! `SCOPE_DIGEST_KEY`: the metadata key of the scope digest an index records with its revision.

/// The store metadata key holding the digest of the scope files the index was last brought up to date under (server
/// spec rule 11, Scope files): `ccting.json`, the root `.gitignore`, the worktree's own `info/exclude`, git's
/// `core.excludesFile` and, in a linked worktree, the common dir's `info/exclude` when it differs from the worktree's
/// own. A catch-up that reads a different digest, none or an empty one (which reads as changed) walks the whole tree
/// again.
pub const SCOPE_DIGEST_KEY: &str = "indexed_scope_digest";
