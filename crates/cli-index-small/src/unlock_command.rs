//! `unlock_command`: the fork's `unlock [path]` command (codegraph.ts:2545-2576 at `4fdda779`).

use cli_index_locks::repair_lock;
use cli_index_unlock::run_unlock;
use cli_index_unlock::UnlockDeps;
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::store::location::is_initialized;
use std::io::Write;
use std::path::Path;

/// Runs `unlock` from `cwd` (`run_unlock`) for the project the path resolves to (the nearest initialized ancestor,
/// `resolve_project_path`), taking out its `.ccting/ccting.lock` when stale (`repair_lock`). No other lock or
/// pid file is read or removed.
pub fn unlock_command(args: &[String], cwd: &Path, glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let deps = UnlockDeps { resolve: &resolve_project_path, initialized: &is_initialized, repair: &repair_lock };
    run_unlock(args, cwd, glyphs, out, err, &deps)
}
