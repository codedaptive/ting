//! Immutable, call-local source inputs. Prior state is typed and trusted, never read from wire args.
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_session::ExploreProjectState;
use tool_support_project::IndexedProject;
pub struct RenderContext<'a> {
    pub project: &'a IndexedProject,
    pub gather: &'a ExploreGather,
    pub flow: &'a ExploreFlow,
    pub budget: ExploreOutputBudget,
    pub max_files: usize,
    pub prior: Option<&'a ExploreProjectState>,
    pub numbered: bool,
    pub dedup: bool,
    pub adaptive: bool,
}
