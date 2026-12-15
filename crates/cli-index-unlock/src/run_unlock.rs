//! `run_unlock`: the fork's `unlock [path]` action (codegraph.ts:2545-2576 at `4fdda779`) over its dependencies.

use cli_index_holder::LockRepair;
use super::unlock_deps::UnlockDeps;
use ::cli_support_terminal::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

/// Runs `unlock`: help (`-h`/`--help` before `--`) on `out`, exit 0; a parse error (`unknown_option_or_path`) on
/// `err`, exit 1. For the project `deps.resolve` gives: not initialized is the red error on `err` and exit 0, as the
/// fork's (it reports and returns without exiting 1), and the lock is not touched; otherwise `deps.repair`'s
/// outcome: nothing to do or removed on `out`, exit 0; held, contended or an error in red on `err`, exit 1. A
/// failed write of a success or of the not-initialized line is exit 1.
pub fn run_unlock(
    args: &[String],
    cwd: &Path,
    g: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
    deps: &UnlockDeps,
) -> i32 {
    if args.iter().take_while(|a| a.as_str() != "--").any(|a| a == "-h" || a == "--help") {
        let help = format!(
            "Usage: {PROGRAM_NAME} unlock [options] [path]\n\nRemove a stale lock file that is blocking indexing\n\n\
             Options:\n  -h, --help  display help for command\n"
        );
        return i32::from(write!(out, "{help}").is_err());
    }
    let path = match unknown_option_or_path(args) {
        Ok(path) => path,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        },
    };
    let project = (deps.resolve)(path, cwd);
    let failed = g.colors.paint(g.colors.red, g.err);
    if !(deps.initialized)(&project) {
        return i32::from(writeln!(err, "{failed} Ting not initialized in {}", project.display()).is_err());
    }
    let written = match (deps.repair)(&project) {
        Ok(LockRepair::None { .. }) => {
            writeln!(out, "{} No stale lock files found {} nothing to do", g.colors.paint(g.colors.blue, g.info), g.dash)
        },
        Ok(LockRepair::Removed { .. }) => writeln!(
            out,
            "{} Removed stale lock artifacts. You can now run indexing again.",
            g.colors.paint(g.colors.green, g.ok)
        ),
        Ok(LockRepair::Held { message, .. } | LockRepair::Contended { message, .. }) => {
            let _ = writeln!(err, "{failed} {message}");
            return 1;
        },
        Err(e) => {
            let _ = writeln!(err, "{failed} Failed to remove lock: {e}");
            return 1;
        },
    };
    i32::from(written.is_err())
}

/// Commander's parse of `unlock [path]`: the first option before `--` (help is handled before; a bare `-` is a
/// positional) is unknown; more than one positional (everything after the first `--` counts) is too many.
/// Otherwise the path, if one was given.
fn unknown_option_or_path(args: &[String]) -> Result<Option<&str>, String> {
    let (options, rest) = args.split_at(args.iter().position(|a| a == "--").unwrap_or(args.len()));
    if let Some(option) = options.iter().find(|a| a.starts_with('-') && a.as_str() != "-") {
        return Err(format!("error: unknown option '{option}'"));
    }
    let positionals: Vec<&str> = options.iter().chain(rest.iter().skip(1)).map(String::as_str).collect();
    match positionals[..] {
        [] => Ok(None),
        [path] => Ok(Some(path)),
        _ => Err(format!(
            "error: too many arguments for 'unlock'. Expected 1 argument but got {}.",
            positionals.len()
        )),
    }
}
