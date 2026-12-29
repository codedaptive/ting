use crate::orphans::SearchHits;
use std::path::Path;
use vcs::{Revision, Vcs};

pub struct OrphansIoOver<'a> {
    pub vcs: &'a dyn Vcs,
    pub root: &'a Path,
    pub read: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub merge_base: Revision,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
