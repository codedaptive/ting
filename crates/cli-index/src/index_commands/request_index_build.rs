use ::builder::BuildAnswer;
use ::cli_support::Glyphs;
use ::index::IndexProgress;
use ::server_core::fault_log::FaultLog;
use ::server_host::control::{request_project_index, WriteAnswer};
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

pub(crate) fn request_index_build(
    state: &Path,
    faults: &dyn FaultLog, root: &Path, folder: Option<&str>, quiet: bool,
    print: &mut dyn FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()>, g: &Glyphs, out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<WriteAnswer<BuildAnswer>> {
    let start = Instant::now();
    let mut print_error = None;
    let answer = request_project_index(state, faults, root, folder, quiet, !quiet, &mut |report| {
        if print_error.is_none() {
            print_error = print(&IndexProgress::from(report), start.elapsed().as_secs_f64(), out).err();
        }
    }).map_err(io::Error::other)?;
    if let Some(error) = print_error {
        return Err(error);
    }
    if let WriteAnswer::Done(build) = &answer {
        for warning in &build.warnings {
            writeln!(err, "{} {warning}", g.warn)?;
        }
    }
    Ok(answer)
}
