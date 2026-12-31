use ::cli_support::Glyphs;
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_core::protocol::PROJECT_REGISTER_MESSAGE;
use ::server_host::control::request_project_register;
use std::io::Write;
use std::path::Path;

pub(crate) fn run_project_register(state_dir: Option<&Path>, glyphs: &Glyphs, out: &mut dyn Write) -> i32 {
    let colors = glyphs.colors;
    let message = state_dir
        .and_then(|dir| {
            let faults = ::cli_support::process_fault_log(std::env::var(FAULT_LOG_ENV).ok().as_deref(), dir);
            request_project_register(dir, faults.as_ref()).ok()
        })
        .unwrap_or_else(|| PROJECT_REGISTER_MESSAGE.to_string());
    let _ = writeln!(out, "{} {message}", colors.paint(colors.green, glyphs.ok));
    0
}
