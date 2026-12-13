//! `run_project_remove`: `project remove <path>` (fork `worktree-lifecycle/cli.ts:120-129` at `4fdda779`).

use ::builder::registry::unregister_project;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;

/// Unregisters the index root `path` (resolved against `cwd`) belongs to, else `path` as given, the lookup order of
/// `run_project_unpin`; no file is deleted. Prints `Unregistered <path>` with the path as given (not the root), or,
/// when neither is registered, the info line `<path> is not registered - nothing to do`; both return 0. A registry
/// record that cannot be removed is the error on `err` and 1.
pub fn run_project_remove(
    state_dir: &Path,
    cwd: &Path,
    path: &str,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let given = resolve_path(cwd, Path::new(path));
    let removed = match unregister_project(state_dir, &resolve_project_path(Some(path), cwd)) {
        Ok(false) => unregister_project(state_dir, &given),
        other => other,
    };
    match removed {
        Ok(true) => {
            let _ = writeln!(out, "{} Unregistered {}", colors.paint(colors.green, glyphs.ok), given.display());
            0
        }
        Ok(false) => {
            let info = colors.paint(colors.blue, glyphs.info);
            let _ = writeln!(out, "{info} {} is not registered {} nothing to do", given.display(), glyphs.dash);
            0
        }
        Err(why) => {
            let _ = writeln!(err, "{} {why}", colors.paint(colors.red, glyphs.err));
            1
        }
    }
}
