//! `DartLineage`: a Dart type and the types above it, in the order the walk found them.

/// A Dart type and every type it extends, mixes in or implements, each with its supertype distance, in the order the
/// breadth-first walk found them (fork `dartLineage`'s `Map`, `name-matcher.ts:6221`, which keeps insertion order).
/// It holds at most 40 entries (`dart_lineage`), so lookups scan the entries in order. The entries are read and
/// written only through its methods, beside it in this folder.
#[derive(Debug, Default)]
pub struct DartLineage {
    pub entries: Vec<(String, u32)>,
}
