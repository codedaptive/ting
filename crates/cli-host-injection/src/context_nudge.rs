//! `context_nudge`: the hook's "pass projectPath" lines (fork `nudge`, `codegraph.ts` :1760).

use std::path::PathBuf;

/// `lead` on its own line, then one `  - projectPath: "<path>"` line per project, in order. A follow-up
/// `explore` on a sub-project needs its path spelled out, since the working directory is not its root.
pub(super) fn context_nudge(projects: &[PathBuf], lead: &str) -> String {
    let lines: Vec<String> =
        projects.iter().map(|p| format!("  - projectPath: \"{}\"", p.display())).collect();
    format!("{lead}\n{}\n", lines.join("\n"))
}
