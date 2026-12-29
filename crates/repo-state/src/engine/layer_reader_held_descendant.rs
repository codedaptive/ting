use std::path::Path;

use super::layer_reader::LayerReader;
use super::{HeldVerdict, SparseNotRead};

impl LayerReader<'_> {
    pub(super) fn has_held_descendant(&self, path: &Path, rel: &str) -> Result<bool, SparseNotRead> {
        if self.folder_verdict(rel) == HeldVerdict::Unknown {
            return Err(SparseNotRead);
        }
        for prefix in (self.held_prefixes)(rel).unwrap_or_default() {
            let rest = if rel.is_empty() {
                Some(prefix.as_str())
            } else {
                prefix.strip_prefix(rel).and_then(|rest| rest.strip_prefix('/'))
            };
            let Some(rest) = rest else {
                continue;
            };
            if (self.held)(&prefix) == HeldVerdict::Unknown {
                return Err(SparseNotRead);
            }
            if self.disk.metadata(&path.join(rest)).is_ok() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
