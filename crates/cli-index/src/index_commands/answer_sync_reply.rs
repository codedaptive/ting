use super::report_sync_answer;
use crate::index_support::IndexOptions;
use ::cli_support::Glyphs;
use ::server_core::protocol::building_answer::building_answer;
use ::server_host::control::ProjectSyncReply;
use std::io::{self, Write};
use std::path::Path;

pub(super) fn answer_sync_reply(
    root: &Path, reply: &ProjectSyncReply, options: &IndexOptions, g: &Glyphs,
    out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    match reply {
        ProjectSyncReply::Building { queue_place } => {
            let (note, code) = building_answer(root, *queue_place, false);
            if !options.quiet { writeln!(out, "{note}")?; }
            Ok(code)
        }
        ProjectSyncReply::Synced(answer) => report_sync_answer(answer, options, g, out, err),
    }
}
