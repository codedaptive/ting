//! The kinds of clack log line.

/// Which clack `log` call a line is (`@clack/prompts` 1.3.0): it picks the line's symbol and colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClackLevel {
    /// `log.success`: the green success symbol.
    Success,
    /// `log.info`: the blue info symbol.
    Info,
    /// `log.warn`: the yellow warn symbol.
    Warn,
    /// `log.error`: the red error symbol.
    Error,
    /// `log.message`: the gray rail.
    Message,
}
