use super::super::{flow::ExploreFlow, gather::ExploreGather};
use crate::explore::diagnostics::ExploreOutputBudget;
use crate::explore::session::ExploreProjectState;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
pub(crate) struct RenderContext<'a> {
    pub project: &'a IndexedProject,
    pub top: SparseTop,
    pub gather: &'a ExploreGather,
    pub flow: &'a ExploreFlow,
    pub budget: ExploreOutputBudget,
    pub max_files: usize,
    pub prior: Option<&'a ExploreProjectState>,
    pub numbered: bool,
    pub dedup: bool,
    pub adaptive: bool,
}
