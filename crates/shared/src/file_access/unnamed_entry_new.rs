use std::path::Path;

use super::{EntryKind, LinkTarget, UnnamedEntry};

impl UnnamedEntry {
    pub fn new(
        path: &Path,
        kind: EntryKind,
        lossy_name: String,
        target: Option<LinkTarget>,
    ) -> Self {
        Self {
            kind,
            extension: path.extension().map(|ext| ext.as_encoded_bytes().to_vec()),
            target,
            lossy_name,
        }
    }
}
