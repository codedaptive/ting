use std::path::PathBuf;

use ::shared::EntryKind;

pub(super) struct UnnamedMatch {
    pub(super) path: PathBuf,
    pub(super) raw: Option<PathBuf>,
    pub(super) kind: EntryKind,
    pub(super) classification: Option<String>,
    pub(super) key: (String, usize),
}
