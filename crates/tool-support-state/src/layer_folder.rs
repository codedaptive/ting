//! `layer_folder`: the folder an index layer belongs to.

use std::path::Path;

/// The folder the index layer whose database file is at `path` belongs to. The file sits at
/// `<folder>/<data dir>/<DATABASE_FILENAME>` (`::store::location::DATABASE_FILENAME`), so it is the file's
/// grandparent, or its parent when it has none, or `path` itself when it has neither.
pub fn layer_folder(path: &Path) -> &Path {
    path.parent().map(|parent| parent.parent().unwrap_or(parent)).unwrap_or(path)
}
