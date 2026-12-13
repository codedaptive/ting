//! `GoPackageReader`: the package each Go file under a project root declares, read once per file.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

/// Reads the `package` clause of Go files under `root` on demand. The clause is the authority for a package
/// qualifier (a module's root package has no directory; a `v2/` directory keeps its parent's name) and it is not
/// in the index, so it is read from the file, each path once.
#[derive(Debug)]
pub struct GoPackageReader {
    pub(super) root: PathBuf,
    pub(super) cache: RefCell<HashMap<String, Option<String>>>,
}
