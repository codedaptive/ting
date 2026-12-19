use ::builder::registry::ProjectKind;
use ::cli_support::{cli_data_folder, Glyphs};
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_host::control::{request_project_register, ControlFailure};
use ::shared::git::{canonical_path, resolve_path};
use std::io::Write;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_project_register(
    state_dir: &Path,
    cwd: &Path,
    folder: &str,
    base: &str,
    kind: ProjectKind,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let failed = colors.paint(colors.red, glyphs.err);
    let folder = resolve_path(cwd, Path::new(folder));
    let base = resolve_path(cwd, Path::new(base));
    if let Some(missing) = [&folder, &base].into_iter().find(|path| !path.exists()) {
        let _ = writeln!(err, "{failed} No such directory: {}", missing.display());
        return 1;
    }
    let base = canonical_path(&base).to_string_lossy().into_owned();
    let data_folder = cli_data_folder(&|key| std::env::var(key).ok());
    let faults = ::cli_support::process_fault_log(std::env::var(FAULT_LOG_ENV).ok().as_deref(), state_dir);
    let why = match request_project_register(state_dir, faults.as_ref(), &folder, &base, kind, data_folder.as_deref()) {
        Ok(rec) => {
            let _ = writeln!(out, "{} Registered {} over {base}", colors.paint(colors.green, glyphs.ok), rec.root);
            return 0;
        }
        Err(ControlFailure::Failed(why)) => why,
        Err(ControlFailure::NotInitialized) => format!("the Ting server did not register {}", folder.display()),
    };
    let _ = writeln!(err, "{failed} {why}");
    1
}
