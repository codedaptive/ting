use super::request_index_build;
use ::builder::BuildAnswer;
use ::cli_support::Glyphs;
use ::index::IndexProgress;
use ::server_core::protocol::building_answer::building_answer;
use ::server_host::control::WriteAnswer;
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn reindex_build(
    state: &Path,
    root: &Path,
    folder: Option<&str>,
    print: &mut dyn FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()>,
    g: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<BuildAnswer> {
    match request_index_build(state, root, folder, false, print, g, out, err)? {
        WriteAnswer::Done(build) => Ok(build),
        WriteAnswer::Building(place) => Err(io::Error::other(building_answer(root, place, false).0)),
    }
}
