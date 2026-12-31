use std::path::PathBuf;

use ::shared::UnnamedEntry;

pub(in crate::discover) struct GitUnnamed {
    pub(super) parent: String,
    pub(super) raw: PathBuf,
    pub(super) entry: UnnamedEntry,
}
