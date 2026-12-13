//! Colour wrapping for command-line text.

use super::colors::Colors;

impl Colors {
    /// Wraps text with the supplied code and this palette's reset, like the fork's
    /// chalk wrappers (`src/bin/codegraph.ts:210-220` at `4fdda779`).
    pub fn paint(&self, code: &str, text: &str) -> String {
        format!("{code}{text}{}", self.reset)
    }
}
