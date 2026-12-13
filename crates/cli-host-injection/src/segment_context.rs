//! `segment_context`: the block the hook injects for the MEDIUM tier's segment matches (fork `codegraph.ts`
//! :1830-1841 at `4fdda779`).

use std::path::Path;

use ::tool_support::project::SegmentMatch;

use cli_host_frontload::FrontloadPlan;
use super::other_projects::other_projects;

/// A `<ccting_context>` block listing every match of the project at `root` with its kind, file and line, and
/// asking the agent for one explore over the names; the first three names are the example query. It runs no
/// explore: prose matches show only that the symbols are related, so the agent writes the query. A project found by
/// the sub-project scan is named in the hint, and the plan's other sub-projects are listed after it.
pub(super) fn segment_context(matches: &[SegmentMatch], plan: &FrontloadPlan, root: &Path) -> String {
    let lines: Vec<String> = matches
        .iter()
        .map(|m| format!("  - {} ({} — {}:{})", m.name, m.kind.as_str(), m.file_path, m.start_line))
        .collect();
    let example: Vec<&str> = matches.iter().take(3).map(|m| m.name.as_str()).collect();
    let project_hint =
        if plan.via_sub_scan { format!(" with projectPath: \"{}\"", root.display()) } else { String::new() };
    format!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before \
         searching files.\">\nThis project's Ting index contains symbols matching this request:\n{}\nCall \
         explore ONCE{project_hint} with the relevant names in one query (e.g. \"{}\") to get their source, \
         call paths, and blast radius — cheaper and more complete than Read/Grep.\n{others}</ccting_context>\n",
        lines.join("\n"),
        example.join(" "),
        others = other_projects(plan)
    )
}
