//! `MAX_SOURCE_FILE_SIZE_BYTES`: the largest file Tessera parses.

/// 1 MB, the fork's limit (`src/file-limits.ts`). Generated bundles, minified sources and archives above it yield no
/// useful symbols; it covers essentially all hand-written source. A file over it is recorded but never read.
pub const MAX_SOURCE_FILE_SIZE_BYTES: u64 = 1024 * 1024;
