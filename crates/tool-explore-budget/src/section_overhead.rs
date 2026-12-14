//! Header cost is charged in the render envelope, not the allocator's flat per-file reservation units.
use crate::section_cost;
use tool_explore_notes::file_section_header;
use tool_explore_diagnostics::ExploreOutputBudget;
use tool_explore_rank::ExploreFileGroup;
pub fn section_overhead(budget: ExploreOutputBudget, group: &ExploreFileGroup) -> usize {
    let mut names = Vec::new();
    for n in &group.nodes {
        let label = format!("{}({})", n.name, n.kind);
        if !names.contains(&label) {
            names.push(label);
        }
    }
    names.truncate(budget.max_symbols_in_file_header);
    let header = file_section_header(&group.path, &names.join(", "));
    let language = group.nodes.first().map_or(0, |n| n.language.to_string().len());
    section_cost(&header, "", language)
}
