//! Why a Python expression has no shape yet.

/// Whether a scanned expression is complete (fork `pythonExprScan`'s `open`, name-matcher.ts:27936,
/// `'none' | 'continues' | 'broken'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PythonExprOpen {
    /// Complete: it has a shape.
    Closed,
    /// A bracket or triple-quoted string still open, or a trailing `\`: the next line continues it.
    Continues,
    /// A single-line string left open or a bracket closed that was never opened: no further line repairs it.
    Broken,
}
