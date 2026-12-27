use std::path::Path;

use ccvcslib::{Revision, Vcs};
use crate::FileSource;

pub struct RevisionFileSource<'a, V: Vcs + ?Sized> {
    pub vcs: &'a V,
    pub root: &'a Path,
    pub revision: Option<&'a Revision>,
    pub held: &'a dyn FileSource,
    pub is_held: &'a (dyn Fn(&str) -> bool + Sync),
}
