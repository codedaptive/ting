use super::layer_reader::LayerReader;
use super::{HeldVerdict, SparseNotRead};
use ::shared::EntryKind;

impl LayerReader<'_> {
    pub(super) fn child_key(rel: &str, name: &str, kind: EntryKind) -> String {
        let mut key = Self::child_relative(rel, name);
        if kind == EntryKind::Directory {
            key.push('/');
        }
        key
    }

    pub(super) fn holds_child(
        &self,
        rel: &str,
        name: &str,
        kind: EntryKind,
    ) -> Result<bool, SparseNotRead> {
        match (self.held)(&Self::child_key(rel, name, kind)) {
            HeldVerdict::Held => Ok(true),
            HeldVerdict::NotHeld => Ok(false),
            HeldVerdict::Unknown => Err(SparseNotRead),
        }
    }
}
