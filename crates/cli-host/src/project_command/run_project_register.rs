use ::cli_support::Glyphs;
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_host::control::{request_project_register, ControlFailure};
use std::io::Write;
use std::path::Path;

pub(crate) fn run_project_register(
    state_dir: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let faults = ::cli_support::process_fault_log(std::env::var(FAULT_LOG_ENV).ok().as_deref(), state_dir);
    let why = match request_project_register(state_dir, faults.as_ref()) {
        Ok(message) => {
            let _ = writeln!(out, "{} {message}", colors.paint(colors.green, glyphs.ok));
            return 0;
        }
        Err(ControlFailure::Failed(why)) => why,
        Err(ControlFailure::NotInitialized) => "the Ting server did not answer project register".to_string(),
    };
    let _ = writeln!(err, "{} {why}", colors.paint(colors.red, glyphs.err));
    1
}
