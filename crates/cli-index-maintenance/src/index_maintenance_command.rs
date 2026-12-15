//! Injectable entry point for the four finite index-maintenance commands.

use super::index_command_help::index_command_help;
use ::cli_support_server::resolve_project_path;
use cli_index_actions::run_index;
use cli_index_actions::run_init;
use cli_index_actions::run_sync;
use cli_index_actions::run_uninit;
use cli_index_progress::parse_index_args;
use cli_index_progress::IndexOptions;
use ::cli_support_terminal::{clack_log, ClackLevel, Glyphs};
use ::cli_support_server::ServeEnv;
use ::shared_paths::resolve_path;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// Parses and dispatches init, uninit, index or sync, returning command status with command-specific diagnostic streams.
/// Past their local refusals and checks, each asks the machine server's builder, reaching or starting the server,
/// and the builder does every data-folder write; the CLI composes no store or index internals.
/// `terminal` says stdin is a terminal: `index` then offers to opt gitignored nested repositories in with a prompt on
/// `input`, and `init` does so only without `--yes`; otherwise the offer prints its opt-in hint.
pub fn index_maintenance_command(
    command: &str, args: &[String], cwd: &Path, env: &ServeEnv, g: &Glyphs, terminal: bool,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> i32 {
    if !["init", "uninit", "index", "sync"].contains(&command) {
        let _ = writeln!(err, "error: unknown command '{command}'");
        return 1;
    }
    if args.iter().take_while(|a| a.as_str() != "--").any(|a| a == "--help" || a == "-h") {
        return i32::from(write!(out, "{}", index_command_help(command)).is_err());
    }
    let options = match parse_index_args(command, args) {
        Ok(options) => options,
        Err(message) => { let _ = writeln!(err, "{message}"); return 1; }
    };
    match dispatch_index_command(command, &options, cwd, env, g, terminal, input, out, err) {
        Ok(status) => status,
        Err(error) => {
            print_command_error(command, options.quiet, &error, g, out, err);
            1
        }
    }
}

fn dispatch_index_command(
    command: &str, options: &IndexOptions, cwd: &Path, env: &ServeEnv, g: &Glyphs, terminal: bool,
    input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    match command {
        "init" => {
            let root = resolve_path(cwd, Path::new(options.path.as_deref().filter(|p| !p.is_empty()).unwrap_or(".")));
            run_init(&root, options, terminal, env, g, input, out, err)
        },
        "index" => run_index(cwd, options, terminal, env, g, input, out, err),
        "sync" => run_sync(&resolve_project_path(options.path.as_deref(), cwd), options, env, g, out, err),
        "uninit" => run_uninit(&resolve_project_path(options.path.as_deref(), cwd), options, env, g, input, out, err),
        _ => { let _ = writeln!(err, "error: unknown command '{command}'"); Ok(1) },
    }
}

/// Prints a command's failure line. init's is the fork's `clack.log.error` (codegraph.ts:835), in clack's frame;
/// index, uninit and sync use the fork's `error` helper, whose glyph is red (codegraph.ts:1084, 919, 1162).
fn print_command_error(
    command: &str, quiet: bool, error: &io::Error, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) {
    let red_err = g.colors.paint(g.colors.red, g.err);
    match command {
        "init" => { let _ = clack_log(ClackLevel::Error, &format!("Failed: {error}"), g, out); },
        "index" => { let _ = writeln!(err, "{red_err} Failed to index: {error}"); },
        "uninit" => { let _ = writeln!(err, "{red_err} Failed to uninitialize: {error}"); },
        "sync" if !quiet => { let _ = writeln!(err, "{red_err} Failed to sync: {error}"); },
        _ => {},
    }
}
