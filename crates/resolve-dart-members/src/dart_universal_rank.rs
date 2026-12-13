//! `DART_UNIVERSAL_RANK`: how far an extension on a type parameter ranks.

/// Past any lineage's depth (a lineage holds at most 40 types, `dart_lineage`): an extension `on` a type parameter of
/// its own (`extension ObjectX<T> on T`) is the least specific one, after every extension that names a type of the
/// lineage (fork `DART_UNIVERSAL_RANK`, `name-matcher.ts:5133`). Added to `DART_EXTENSION_RANK` like a lineage depth.
pub(crate) const DART_UNIVERSAL_RANK: u32 = 100;
