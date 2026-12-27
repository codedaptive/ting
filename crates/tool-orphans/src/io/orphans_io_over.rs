use crate::orphans::SearchHits;
use shared::FileSource;
use std::path::Path;
use vcs::{Revision, Vcs};

pub struct OrphansIoOver<'a> {
    pub vcs: &'a dyn Vcs,
    pub root: &'a Path,
    pub files: &'a dyn FileSource,
    pub merge_base: Revision,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
