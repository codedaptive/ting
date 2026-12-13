//! `FileOutcome`: what happened to one file in a cold build.

/// How `extract_one_with` ended for a file, which decides the `IndexResult` count it adds to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileOutcome {
    /// Extracted with nodes, or tracked at file level without nodes; recorded and counted indexed.
    Indexed,
    /// Extraction returned an error-severity entry without nodes, or a `parser_error`: recorded with its errors;
    /// counted errored.
    Errored,
    /// No nodes, error-severity entries or `parser_error` in a language not tracked at file level: recorded; counted skipped.
    Empty,
    /// Over the size limit: recorded under its oversize stamp with the `size_exceeded` warning and no nodes;
    /// counted indexed in a file-level language, skipped otherwise.
    Oversize,
    /// A language no extractor serves yet: recorded with no nodes and a `no_extractor` warning.
    Unsupported,
    /// The kernel declined it (`defer:`) and no walker recovered it: the language has no walker, or the guarded
    /// walk failed. Recorded with no nodes and a `kernel_defer` error (fork tree-sitter.ts:10238-10251).
    Deferred,
    /// The kernel failed, its tables did not decode, or extraction was cancelled: recorded with no nodes and the error.
    Failed,
    /// Not text to index (a `.ts` file that is an MPEG transport stream): no record.
    Skipped,
    /// The file could not be read (gone, not a regular file, no permission): no record, a `read_error` error.
    ReadError,
}
