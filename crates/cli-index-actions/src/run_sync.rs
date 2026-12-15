//! Incremental CLI sync: the machine server's builder syncs the project, the CLI reaching or starting the server
//! as every routed command does; the CLI never writes the index itself (server spec rule 40).

use cli_index_notices::report_sync_answer;
use cli_index_progress::IndexOptions;
use cli_support_requests::cli_data_folder;
use cli_support_terminal::Glyphs;
use ::cli_support_server::ServeEnv;
use ::server_host_control::control::request_project_sync;
use cli_request_api::ControlFailure;
use ::store_location::is_initialized;
use std::io::{self, Write};
use std::path::Path;

/// Asks the machine server's builder to sync `root` in the CLI's data folder (`cli_data_folder`, the raw
/// `CCTING_DIR`; `request_project_sync`) and prints its answer. The state dir comes from `state_dir_for_serve`:
/// its `CCTING_NO_DAEMON` notice goes to `err` even when quiet (server spec rule 42), and a state dir that cannot
/// be named is the returned failure. A failed request is the returned failure, which the dispatcher prints; the
/// not-initialized failure any control request can return prints the not-initialized line and exits 1, as the local
/// check does. Quiet suppresses ordinary output, the control request's notices and failure diagnostics. The
/// not-initialized glyph is red, as the fork's `error` helper prints it (codegraph.ts:1102).
pub fn run_sync(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if !is_initialized(root) {
        return not_initialized(root, options, g, err);
    }
    let state = env.state_dir_for_serve(err).map_err(io::Error::other)?;
    if !options.quiet { writeln!(out, "Syncing Ting")?; }
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    match request_project_sync(&state, root, folder.as_deref(), !options.quiet) {
        Ok(answer) => report_sync_answer(&answer, options, g, out, err),
        Err(ControlFailure::Failed(message)) => Err(io::Error::other(message)),
        Err(ControlFailure::NotInitialized) => not_initialized(root, options, g, err),
    }
}

/// The not-initialized line (unless quiet) and exit 1.
fn not_initialized(root: &Path, options: &IndexOptions, g: &Glyphs, err: &mut dyn Write) -> io::Result<i32> {
    if !options.quiet { writeln!(err, "{} Ting not initialized in {}", g.colors.paint(g.colors.red, g.err), root.display())?; }
    Ok(1)
}
