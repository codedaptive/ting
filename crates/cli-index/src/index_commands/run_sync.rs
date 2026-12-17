//! Incremental CLI sync: the machine server's builder syncs the project, the CLI reaching or starting the server
//! as every routed command does; the CLI never writes the index itself (server spec rule 40).

use super::report_sync_answer;
use crate::index_support::IndexOptions;
use ::cli_support::{cli_data_folder, Glyphs};
use ::cli_support::ServeEnv;
use ::server_host::control::{request_project_sync, ControlFailure};
use ::store::location::is_initialized;
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn run_sync(
    root: &Path, options: &IndexOptions, env: &ServeEnv, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    let state = env.state_dir_for_serve(err);
    if !is_initialized(root) && !state.as_ref().is_ok_and(|dir| ::builder::registry::project_layer_of(dir, root).is_some()) {
        return not_initialized(root, options, g, err);
    }
    let state = state.map_err(io::Error::other)?;
    if !options.quiet { writeln!(out, "Syncing Ting")?; }
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    match request_project_sync(&state, root, folder.as_deref(), !options.quiet) {
        Ok(None) => {
            if !options.quiet { writeln!(out, "{}", ::server_core::protocol::building_note::building_note(root))?; }
            Ok(0)
        }
        Ok(Some(answer)) => report_sync_answer(&answer, options, g, out, err),
        Err(ControlFailure::Failed(message)) => Err(io::Error::other(message)),
        Err(ControlFailure::NotInitialized) => not_initialized(root, options, g, err),
    }
}

/// The not-initialized line (unless quiet) and exit 1.
fn not_initialized(root: &Path, options: &IndexOptions, g: &Glyphs, err: &mut dyn Write) -> io::Result<i32> {
    if !options.quiet { writeln!(err, "{} Ting not initialized in {}", g.colors.paint(g.colors.red, g.err), root.display())?; }
    Ok(1)
}
