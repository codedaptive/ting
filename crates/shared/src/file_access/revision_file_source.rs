use std::path::Path;
use std::sync::OnceLock;

use ccvcslib::{Revision, Vcs};
use crate::FileSourceError;
use super::held_paths::HeldPaths;
use super::revision_entries::RevisionEntries;

pub struct RevisionFileSource<'a, V: Vcs + ?Sized> {
    pub vcs: &'a V,
    pub root: &'a Path,
    pub revision: Option<&'a Revision>,
    pub held: Option<HeldPaths<'a>>,
    pub(super) entries: OnceLock<Result<RevisionEntries, FileSourceError>>,
}

impl<'a, V: Vcs + ?Sized> RevisionFileSource<'a, V> {
    pub fn new(vcs: &'a V, root: &'a Path, revision: Option<&'a Revision>, held: Option<HeldPaths<'a>>) -> Self {
        Self { vcs, root, revision, held, entries: OnceLock::new() }
    }
}
