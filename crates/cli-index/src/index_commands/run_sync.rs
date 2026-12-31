use super::answer_sync_reply;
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
    if let Some(guidance) = ::server_core::protocol::lineage_guidance_over(root) {
        return ::cli_support::write_lineage_guidance(&guidance, false, out);
    }
    let state = env.state_dir_for_serve(err);
    if !is_initialized(root) && !state.as_ref().is_ok_and(|dir| ::builder::open_own_layer(dir, root, None).is_some()) {
        return not_initialized(root, options, g, err);
    }
    let state = state.map_err(io::Error::other)?;
    if !options.quiet { writeln!(out, "Syncing Ting")?; }
    let faults = ::cli_support::process_fault_log(env.fault_log.as_deref(), &state);
    let folder = cli_data_folder(&|key| std::env::var(key).ok());
    match request_project_sync(&state, faults.as_ref(), root, folder.as_deref(), !options.quiet) {
        Ok(reply) => answer_sync_reply(root, &reply, options, g, out, err),
        Err(ControlFailure::Failed(message)) => Err(io::Error::other(message)),
        Err(ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage) => {
            not_initialized(root, options, g, err)
        }
    }
}

fn not_initialized(root: &Path, options: &IndexOptions, g: &Glyphs, err: &mut dyn Write) -> io::Result<i32> {
    if !options.quiet { writeln!(err, "{} Ting not initialized in {}", g.colors.paint(g.colors.red, g.err), root.display())?; }
    Ok(1)
}
