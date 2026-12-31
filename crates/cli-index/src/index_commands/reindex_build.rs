use super::request_index_build;
use ::builder::BuildAnswer;
use ::cli_support::{write_building_answer, Glyphs};
use ::index::IndexProgress;
use ::server_core::fault_log::FaultLog;
use ::server_host::control::WriteAnswer;
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn reindex_build(
    state: &Path,
    faults: &dyn FaultLog,
    root: &Path,
    folder: Option<&str>,
    print: &mut dyn FnMut(&IndexProgress, f64, &mut dyn Write) -> io::Result<()>,
    g: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Option<Result<BuildAnswer, String>>> {
    match request_index_build(state, faults, root, folder, false, print, g, out, err)? {
        WriteAnswer::Done(build) => Ok(Some(Ok(build))),
        WriteAnswer::Guidance(guidance) => Ok(Some(Err(guidance))),
        WriteAnswer::Building(place) => {
            write_building_answer(root, place, false, out)?;
            Ok(None)
        }
    }
}
