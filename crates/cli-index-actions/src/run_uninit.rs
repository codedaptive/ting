//! Remove one initialized project, through the machine server's builder, and its owned git sync-hook blocks.

use cli_index_progress::IndexOptions;
use cli_support_requests::cli_data_folder;
use cli_support_terminal::Glyphs;
use ::cli_support_server::ServeEnv;
use ::server_host_control::control::request_project_uninit;
use ::store_location::is_initialized;
use ::index_hooks::remove_git_sync_hook_vcs;
use ccvcslib::GitVcs;
use ::index_hooks::DEFAULT_SYNC_HOOKS;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// The fork's uninit confirmation: only an exact case-insensitive `y` consents; EOF cancels.
/// An uninitialized path and cancelled confirmation are successful no-ops. The machine server's builder removes the
/// data folder (`request_project_uninit`); its refusal (a rebuild in progress, a held writer) is the returned
/// failure, which the dispatcher prints, and nothing is deleted. The state dir's `CCTING_NO_DAEMON` notice goes
/// to `err`. The git hooks are the CLI's to clean, after the removal; hook cleanup preserves unrelated user content.
/// Glyphs take the fork's helper colours (codegraph.ts:873-910); the prompt is yellow whole, as the fork's
/// `chalk.yellow` wraps the entire question (codegraph.ts:883).
pub fn run_uninit(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let c = &g.colors;
    if !is_initialized(root) {
        writeln!(out, "{} Ting is not initialized in {}", c.paint(c.yellow, g.warn), root.display())?;
        return Ok(0);
    }
    if !options.force {
        write!(out, "{}", c.paint(c.yellow, &format!("{} This will permanently delete all Ting data. Continue? (y/N) ", g.warn)))?;
        out.flush()?;
        let mut answer = String::new(); input.read_line(&mut answer)?;
        if !answer.trim_end_matches(['\r', '\n']).eq_ignore_ascii_case("y") {
            writeln!(out, "{} Cancelled", c.paint(c.blue, g.info))?;
            return Ok(0);
        }
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    request_project_uninit(&state, root, folder.as_deref(), true).map_err(io::Error::other)?;
    let removed = remove_git_sync_hook_vcs(&GitVcs::default(), root, &DEFAULT_SYNC_HOOKS);
    if !removed.installed.is_empty() {
        let names = removed.installed.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
        let plural = if removed.installed.len() > 1 { "s" } else { "" };
        writeln!(out, "{} Removed git {names} sync hook{plural}", c.paint(c.blue, g.info))?;
    }
    writeln!(out, "{} Removed Ting from {}", c.paint(c.green, g.ok), root.display())?;
    Ok(0)
}
