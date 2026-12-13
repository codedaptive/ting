//! `INDEXED_WITH_EXTRACTION_VERSION_KEY`: the metadata key of the extraction version the store was last fully
//! indexed with.

/// The store metadata key holding `EXTRACTION_VERSION` as of the full index that last succeeded with at least one
/// file indexed (the fork's `indexed_with_extraction_version`, same name, so the values mean the same: `4fdda779`,
/// `src/index.ts`:903-907). A sync never writes it.
pub const INDEXED_WITH_EXTRACTION_VERSION_KEY: &str = "indexed_with_extraction_version";
