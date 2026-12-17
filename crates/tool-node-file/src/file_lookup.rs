//! `FileLookup`: what a `node` file argument resolved to.

use ::shared_model::FileRecord;

/// What `resolve_indexed_file` returns.
#[derive(Debug, Clone, PartialEq)]
pub struct FileLookup {
    /// The one indexed file the argument names, if it names one.
    pub file: Option<FileRecord>,
    /// The files it could mean when it names several (by path suffix, else by substring).
    pub candidates: Vec<FileRecord>,
    /// The argument as the answer quotes it: as given, or without the line suffix that was read off it.
    pub shown: String,
    /// The first line a `:12`, `:12-40`, `#L12` or `#L12-L40` suffix asked for, read as JavaScript's `Number` reads
    /// the digits (correctly rounded); `None` when it is 0 or not finite.
    pub start: Option<f64>,
    /// How many lines the suffix's range spans, when it gave an end at or after its start: `end - start + 1` in
    /// JavaScript numbers, saturated to a `usize`.
    pub count: Option<usize>,
}
