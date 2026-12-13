//! `SEARCH_SCHEMA_VERSION`: the sidecar format this code reads and writes.

/// The version `search_schema` declares. A reader finding a version outside `OLDEST_READABLE_SEARCH_SCHEMA_VERSION` to
/// this one answers as if there were no sidecar (the ranker then searches without it); the writer refuses a higher
/// one and migrates a lower one to this. Format 1 is the first, format 2 adds `search_meta.store_revision`, format 3
/// has only the document rows and metadata (vocabulary and match sets come from the Kit's built index), and format 4
/// adds `search_meta.stamp_basis`, naming the store counter the stamp was taken from.
pub const SEARCH_SCHEMA_VERSION: i32 = 4;

/// Formats 1 to 3 hold the document rows and metadata the reader needs. Format 1's absent `store_revision` reads as
/// `None`, and their absent `stamp_basis` as a stamp with no basis named; formats 1 and 2's `search_terms` and
/// `delta_pads` are not read. All remain readable until the writer migrates them to the current format on its first
/// write.
pub const OLDEST_READABLE_SEARCH_SCHEMA_VERSION: i32 = 1;

/// The kit id of the sidecar's `SchemaDeclaration` (`search_schema`), distinct from the store's `tessera.store`, so
/// the sidecar's version never mixes with the index's.
pub const SEARCH_KIT_ID: &str = "tessera-search";
