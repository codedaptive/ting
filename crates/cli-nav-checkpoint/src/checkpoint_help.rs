//! `checkpoint_help`: Commander 14's help for the fork's `checkpoint` registration (fork 4fdda779
//! extension.ts:23-33), in the 80-column layout `nav_command_help` uses.

use ::shared::PROGRAM_NAME;

/// The usage line, the description wrapped at 80 columns, and the options with their descriptions in one column
/// (column 14), wrapped to the 66 columns left of 80.
pub(crate) fn checkpoint_help() -> String {
    format!(
        "Usage: {PROGRAM_NAME} checkpoint [options] [path]\n\n\
         Show the workspace state the index reflects (git HEAD, uncommitted-change hash,\n\
         files pending); exit 0 fresh, 3 not fresh\n\n\
         Options:\n\
         \x20 --fresh     Bring the index up to date with the working tree first (bounded by\n\
         \x20             CCTING_FRESH_TIMEOUT_MS, default 30000); a sync still running\n\
         \x20             at the bound is waited for after printing, before exit (bounded by\n\
         \x20             CCTING_FRESH_SETTLE_TIMEOUT_MS, default 600000)\n\
         \x20 -j, --json  Output as JSON\n\
         \x20 -h, --help  display help for command\n"
    )
}
