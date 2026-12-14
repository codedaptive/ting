//! Immutable, call-local source inputs. Prior state is typed and trusted, never read from wire args.
use tool_protocol::ProjectHandle;
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_session::ExploreProjectState;
pub struct RenderContext<'a> {
    pub project: &'a dyn ProjectHandle,
    pub gather: &'a ExploreGather,
    pub flow: &'a ExploreFlow,
    pub budget: ExploreOutputBudget,
    pub max_files: usize,
    pub prior: Option<&'a ExploreProjectState>,
    pub numbered: bool,
    pub dedup: bool,
    pub adaptive: bool,
}
