//! `SwiftTypes::lines_of`: a file's source lines.

use std::sync::Arc;

use crate::swift_types::SwiftTypes;

impl SwiftTypes<'_> {
    /// The lines of the file at `path` (split at `\n` or `\r\n`), or `None` when it cannot be read; read once.
    pub fn lines_of(&self, path: &str) -> Option<Arc<Vec<String>>> {
        if let Some(hit) = self.memo.lines.get(path) {
            return hit;
        }
        let lines = self.ctx.read_file(path).map(|text| {
            Arc::new(
                text.split('\n')
                    .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
                    .collect(),
            )
        });
        self.memo.lines.put(path.to_string(), lines)
    }
}
