use crate::orphans::SearchHits;
use tool_support::folder::SparseTop;
use tool_support::project::IndexedProject;

pub struct ProjectIo<'a> {
    pub project: &'a IndexedProject,
    pub top: &'a SparseTop,
    pub search: &'a dyn Fn(&str, usize) -> Result<SearchHits, String>,
}
