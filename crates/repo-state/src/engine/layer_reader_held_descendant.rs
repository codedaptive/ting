use std::path::Path;

use super::layer_reader::LayerReader;

impl LayerReader<'_> {
    pub(super) fn has_held_descendant(&self, path: &Path, rel: &str) -> bool {
        (self.held_prefixes)(rel).is_some_and(|prefixes| {
            prefixes
                .iter()
                .filter_map(|prefix| {
                    if rel.is_empty() {
                        Some(prefix.as_str())
                    } else {
                        prefix.strip_prefix(rel)?.strip_prefix('/')
                    }
                })
                .any(|rest| self.disk.metadata(&path.join(rest)).is_ok())
        })
    }
}
