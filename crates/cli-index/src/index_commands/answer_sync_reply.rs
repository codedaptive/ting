use super::report_sync_answer;
use crate::index_support::IndexOptions;
use ::builder::SyncAnswer;
use ::cli_support::{write_building_answer, Glyphs};
use ::server_host::control::WriteAnswer;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn answer_sync_reply(
    root: &Path, reply: &WriteAnswer<SyncAnswer>, options: &IndexOptions, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    match reply {
        WriteAnswer::Guidance(guidance) => writeln!(out, "{guidance}").map(|()| 1),
        WriteAnswer::Building(_) if options.quiet => Ok(0),
        WriteAnswer::Building(place) => write_building_answer(root, *place, false, out),
        WriteAnswer::Done(answer) => report_sync_answer(answer, options, g, out, err),
    }
}
