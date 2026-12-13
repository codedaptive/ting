//! Access a real, unmodified source line for signature detection and display.
use crate::SourceView;
impl SourceView<'_> {
    pub fn line(&self, line: u32) -> Option<&str> {
        line.checked_sub(1).and_then(|i| self.lines.get(i as usize)).copied()
    }
}
