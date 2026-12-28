use super::layer_reader::LayerReader;
use ::shared::EntryKind;

impl LayerReader<'_> {
    pub(super) fn holds_child(&self, rel: &str, name: &str, kind: EntryKind) -> bool {
        let child = Self::child_relative(rel, name);
        if kind == EntryKind::Directory { !self.folder_left_out(&child) } else { !self.left_out(&child) }
    }
}
