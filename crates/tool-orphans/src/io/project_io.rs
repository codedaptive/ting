use crate::orphans::SearchHits;
use shared::FileSource;
use std::path::Path;

pub struct ProjectIo<'a> {
    pub root: &'a Path,
    pub files: &'a dyn FileSource,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
