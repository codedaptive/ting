//! The MCP sections preceding source, with a summary slot recomputed as the final cap drops sections.
use crate::build_explore_blast::build_explore_blast;
use crate::build_explore_copybooks::build_explore_copybooks;
use crate::build_explore_relationships::build_explore_relationships;
use crate::explore_prefix::ExplorePrefix;
use crate::not_in_index_note::not_in_index_note;
use tool_explore_budget::RenderContext;
pub fn build_explore_prefix(
    ctx: &RenderContext<'_>,
    prefixes: Option<&[String]>,
    flow_text: &str,
) -> Result<ExplorePrefix, String> {
    let mut lines = Vec::new();
    // Joining restores the flow's final newline: the fork concatenates flow.text and the remaining lines.
    if !flow_text.is_empty() {
        lines.push(flow_text.strip_suffix('\n').unwrap_or(flow_text).into());
    }
    let summary_index = lines.len() + 2;
    lines.extend([format!("**Exploration: {}**", ctx.gather.query), String::new(), String::new(), String::new()]);
    let unseen = ctx.project.search().unseen_explore_names(&ctx.gather.unresolved_names)?;
    if !unseen.is_empty() {
        lines.extend([not_in_index_note(&unseen, true), String::new()]);
    }
    for section in [
        build_explore_copybooks(ctx.project, &ctx.gather.match_query, prefixes)?,
        build_explore_blast(ctx.project, ctx.gather, prefixes)?,
        build_explore_relationships(&ctx.gather.subgraph, ctx.budget),
    ] {
        if !section.is_empty() {
            lines.push(section);
        }
    }
    lines.extend([
        "**Source Code**".into(), String::new(),
        "> The code below is the **verbatim, current on-disk source** of these files — re-read from disk on this call and line-numbered, byte-for-byte identical to what the Read tool returns. It is NOT a summary, outline, or stale cache. Treat each block as a Read you have already performed: do not Read a file shown here.".into(),
        String::new(),
    ]);
    Ok(ExplorePrefix { lines, summary_index })
}
