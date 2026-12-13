//! How many nested manifests are read (fork frameworks/package-deps.ts:14-15).

/// Nested manifests read per project, at most: a monorepo with hundreds of packages is sampled, not scanned.
pub(crate) const MAX_MANIFESTS: usize = 24;
