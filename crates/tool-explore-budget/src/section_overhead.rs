//! Header cost is charged in the render envelope, not the allocator's flat per-file reservation units.
use crate::RenderContext;
use search::search::js_length;
use tool_explore_notes::file_section_header;
use tool_explore_rank::ExploreFileGroup;
pub fn section_overhead(ctx: &RenderContext<'_>, group: &ExploreFileGroup) -> usize {
    let mut names = Vec::new();
    for n in &group.nodes {
        let label = format!("{}({})", n.name, n.kind);
        if !names.contains(&label) {
            names.push(label);
        }
    }
    names.truncate(ctx.budget.max_symbols_in_file_header);
    js_length(&file_section_header(&group.path, &names.join(", ")))
        + 2
        + group.nodes.first().map_or(0, |n| n.language.to_string().len())
        + 11
}
