//! `format_project_list`: the output of `project list` (fork `worktree-lifecycle/cli.ts:66-89` at `4fdda779`).

use ::builder_registry::{RegisteredProject, PROJECT_FLAG_PINNED, PROJECT_FLAG_SEEDED};
use ::cli_support_terminal::Glyphs;

/// The registry listing. As JSON: one object holding the records as its array `projects`, pretty-printed with
/// two-space indents, `{"projects": []}` when there are none (the listing reads no index, so it has no `completeness`
/// or `indexState`). As text: one line per record, `<root>  <flags>  registered <time>`, then
/// `  repo <common dir>` when it has a non-empty common dir; the flags are `pinned` and `seeded` joined by `,`, or `-`
/// with neither. An empty registry is the info line `No registered projects.`. Every line ends in a newline.
pub(crate) fn format_project_list(projects: &[RegisteredProject], json: bool, glyphs: &Glyphs) -> String {
    if json {
        // Serialising these plain records cannot fail.
        return serde_json::to_string_pretty(&serde_json::json!({ "projects": projects })).unwrap_or_default() + "\n";
    }
    if projects.is_empty() {
        return format!("{} No registered projects.\n", glyphs.colors.paint(glyphs.colors.blue, glyphs.info));
    }
    projects.iter().map(project_line).collect()
}

fn project_line(project: &RegisteredProject) -> String {
    let names: Vec<&str> = [(PROJECT_FLAG_PINNED, "pinned"), (PROJECT_FLAG_SEEDED, "seeded")]
        .into_iter()
        .filter(|(bit, _)| project.flags & bit != 0)
        .map(|(_, name)| name)
        .collect();
    let flags = if names.is_empty() { "-".to_string() } else { names.join(",") };
    let repo = match project.common_dir.as_deref() {
        Some(dir) if !dir.is_empty() => format!("  repo {dir}"),
        _ => String::new(),
    };
    format!("{}  {flags}  registered {}{repo}\n", project.root, project.registered_at)
}
