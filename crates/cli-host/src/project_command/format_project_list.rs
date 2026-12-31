use ::builder::registry::{RegisteredProject, PROJECT_FLAG_PINNED};
use ::cli_support::Glyphs;

pub(crate) fn format_project_list(projects: &[RegisteredProject], json: bool, glyphs: &Glyphs) -> String {
    if json {
        return serde_json::to_string_pretty(&serde_json::json!({ "projects": projects })).unwrap_or_default() + "\n";
    }
    if projects.is_empty() {
        return format!("{} No registered projects.\n", glyphs.colors.paint(glyphs.colors.blue, glyphs.info));
    }
    projects.iter().map(project_line).collect()
}

fn project_line(project: &RegisteredProject) -> String {
    let flags = if project.flags & PROJECT_FLAG_PINNED != 0 { "pinned" } else { "-" };
    let repo = match project.common_dir.as_deref() {
        Some(dir) if !dir.is_empty() => format!("  repo {dir}"),
        _ => String::new(),
    };
    format!("{}  {flags}  registered {}{repo}\n", project.root, project.registered_at)
}
