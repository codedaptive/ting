//! One rebuild request to the machine server's builder, its progress handed to the caller's printer.
//!
//! It has no unit tests because it needs a running machine server; the integration tests
//! zit_interactive_init_yes_writes_ccting_json_and_reindexes and
//! zit_interactive_index_yes_writes_ccting_json_and_reindexes in
//! crates/tessera/tests/cli/ignored_repo_offer.rs cover it.

use ::builder::BuildAnswer;
use ::cli_support::Glyphs;
use ::index::IndexProgress;
use ::server_host::control::request_project_index;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

/// Asks the builder to rebuild `root` (`request_project_index`, its notices on stderr unless `quiet`) and passes
/// each progress report to `print` with the seconds since the request was sent and `out`, until `print` first
/// fails. A failed request is the error; then the first failed print, once the build returns. The builder's
/// warnings go to `err`, one `"{g.warn} {warning}"` line each, and the build's answer is returned.
pub(crate) fn request_index_build(
    state: &Path, root: &Path, folder: Option<&str>, quiet: bool,
    print: &mut dyn FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()>, g: &Glyphs, out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<BuildAnswer> {
    let start = Instant::now();
    let mut print_error = None;
    let build = request_project_index(state, root, folder, quiet, !quiet, &mut |report| {
        if print_error.is_none() {
            print_error = print(&IndexProgress::from(report), start.elapsed().as_secs_f64(), out).err();
        }
    }).map_err(io::Error::other)?;
    if let Some(error) = print_error {
        return Err(error);
    }
    for warning in &build.warnings {
        writeln!(err, "{} {warning}", g.warn)?;
    }
    Ok(build)
}
