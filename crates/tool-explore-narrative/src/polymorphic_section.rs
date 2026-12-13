//! Applies the interface-dispatch gate to a flow, so the narrative's gate arguments are testable without a project.
use crate::polymorphic_section_due;
use tool_explore_flow::ExploreFlow;

/// The interface-dispatch section for `flow`: `build(flow)` when the section is due (unfocused, two or more named
/// callables), else an empty string; `build` is not called when the section is not due.
pub(crate) fn polymorphic_section(
    flow: &ExploreFlow,
    prefixes: Option<&[String]>,
    build: impl FnOnce(&ExploreFlow) -> String,
) -> String {
    if polymorphic_section_due(flow.named.len(), prefixes.is_some()) {
        build(flow)
    } else {
        String::new()
    }
}
