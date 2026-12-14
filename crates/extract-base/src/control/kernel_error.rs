//! `KernelError`: why `extract_file`, `extract_markup_file` or `extract_language_source_with` gave no `ExtractionResult`.
//!
//! The trait impls sit with the type, as in `src/shared`; the type has no inherent methods.

use std::fmt;

use ::shared_model::Language;

/// Why the kernel gave no result for a file. `Defer` is the expected routing signal, not a fault: the caller takes
/// another extraction path for that file, as the fork's `tryKernelExtract` does on a `defer:` message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelError {
    /// The kernel declined the file: its parse tree has errors, or its nesting is deeper than the thread's stack
    /// allows (`::kernel::stack::run_guarded`). Holds the kernel's message, which contains `defer:`.
    Defer(String),
    /// The kernel has no walker for this language (`KERNEL_LANGUAGES` does not list it): `extract_file`'s refusal.
    Unsupported(Language),
    /// No hand-written extractor for this language: `extract_markup_file`'s refusal, for a kernel language (which
    /// `extract_file` extracts) and for a language extracted nowhere yet.
    NotMarkup(Language),
    /// Any other kernel error (a grammar that failed to load, a parser that returned no tree), with its message.
    Failed(String),
    /// The kernel's tables did not decode: another ABI version, a short table, an index or arena slice out of
    /// range, or JSON that does not parse.
    Decode(String),
    /// The caller's `ExtractCancel` was set, or the kernel's message started `cancel:`; the file's partial result
    /// is discarded.
    Cancelled,
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::Defer(message) => f.write_str(message),
            KernelError::Unsupported(language) => write!(f, "the kernel does not extract {language}"),
            KernelError::NotMarkup(language) => write!(f, "no markup extractor for {language}"),
            KernelError::Failed(message) => write!(f, "kernel extraction failed: {message}"),
            KernelError::Decode(message) => write!(f, "kernel tables did not decode: {message}"),
            KernelError::Cancelled => f.write_str("extraction cancelled"),
        }
    }
}

impl std::error::Error for KernelError {}
