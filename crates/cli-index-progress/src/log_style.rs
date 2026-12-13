//! How an index summary's lines are drawn.

/// Picks the drawing of an index summary's lines: `Plain` writes a glyph and the message, as `index` prints them;
/// `Clack` writes them inside clack's frame, as the fork's `init` does with `@clack/prompts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogStyle {
    /// An unpainted glyph, a space and the message; a message-level line is the message alone.
    Plain,
    /// clack's `log.<level>` line: the gray rail, then the level's symbol and the message.
    Clack,
}
