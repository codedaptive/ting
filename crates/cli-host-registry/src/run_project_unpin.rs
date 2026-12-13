//! `run_project_unpin`: `project unpin <path>` (fork `worktree-lifecycle/cli.ts:108-118` at `4fdda779`).

use ::builder::registry::unpin_project;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;

/// Clears the pinned bit of the record of the index root `path` (resolved against `cwd`) belongs to, which is what
/// pin recorded, else of `path` as given (a removed directory no longer resolves to its index root). Prints
/// `Unpinned <root>` on `out`, or, when neither is registered, the info line `<path> is not registered - nothing to
/// do`; both return 0. A registry write that fails is its error on `err` and 1.
pub fn run_project_unpin(
    state_dir: &Path,
    cwd: &Path,
    path: &str,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let given = resolve_path(cwd, Path::new(path));
    let unpinned = match unpin_project(state_dir, &resolve_project_path(Some(path), cwd)) {
        Ok(None) => unpin_project(state_dir, &given),
        other => other,
    };
    match unpinned {
        Ok(Some(rec)) => {
            let _ = writeln!(out, "{} Unpinned {}", colors.paint(colors.green, glyphs.ok), rec.root);
            0
        }
        Ok(None) => {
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
