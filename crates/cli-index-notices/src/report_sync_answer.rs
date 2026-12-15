//! What the CLI prints and returns for the builder's sync answer.

use cli_index_sync::print_sync_result;
use cli_index_progress::IndexOptions;
use index_data::SyncResult;
use ::cli_support_terminal::Glyphs;
use std::io::{self, Write};

/// Quiet: the exit status alone; otherwise the printed summary, or the failure it returns.
pub fn report_sync_answer(
    answer: &SyncResult, options: &IndexOptions, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write,
) -> io::Result<i32> {
    if options.quiet { return Ok(i32::from(!answer.success)); }
    print_sync_result(answer, g, out, err)?;
    Ok(0)
}
