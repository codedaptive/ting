//! `INDEXED_WITH_VERSION_KEY`: the metadata key of the version of the build that last fully indexed the store.

/// The store metadata key holding the package version of the build whose full index last succeeded with at least
/// one file indexed (the fork's `indexed_with_version`, same name, so the values mean the same: `4fdda779`,
/// `src/index.ts`:903-907). A sync never writes it.
pub const INDEXED_WITH_VERSION_KEY: &str = "indexed_with_version";
