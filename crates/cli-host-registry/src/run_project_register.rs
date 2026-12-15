//! `run_project_register`: `project register <folder> --base <base> [--kind overlay|index]` (spec rule 11).
//! It needs the real machine server and its builder, so it has no sibling test: proved by the integration tests in
//! crates/tessera/tests/cli/project_register_base_check.rs, crates/tessera/tests/cli/project_register.rs and
//! crates/tessera/tests/cli/project_register_command.rs.

use index_data::ProjectKind;
use ::cli_support_terminal::Glyphs;
use ::server_host_control::control::request_project_register;
use cli_request_api::ControlFailure;
use ::shared_paths::{canonical_path, resolve_path};
use std::io::Write;
use std::path::Path;

/// Registers `folder` itself (resolved against `cwd`; not walked up to an index root) as a `kind` layer over `base`
/// (resolved against `cwd`, sent by its canonical path), and never pins it. The machine server of `state_dir` is
/// reached or started and asked on its control connection (`request_project_register`); its builder checks the base
/// (spec rule 11), records the folder's git common dir and writes the registry. Prints `Registered <root> over <base>`
/// on `out` and returns 0. A folder or base that does not exist is `No such directory: <path>` on `err` and 1, and
/// nothing is sent; a registration the builder refuses, or a server that cannot be reached or asked, is its message
/// on `err` and 1.
#[allow(clippy::too_many_arguments)] // the leaf's three arguments beside the shared state dir, cwd, glyphs and streams.
pub fn run_project_register(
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
    let why = match request_project_register(state_dir, &folder, &base, kind) {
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
