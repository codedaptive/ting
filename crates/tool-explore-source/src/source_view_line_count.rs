//! The representable real line range in this snapshot.
use crate::SourceView;
impl SourceView<'_> {
    pub fn line_count(&self) -> u32 {
        self.lines.len().min(u32::MAX as usize) as u32
    }
}
