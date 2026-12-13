//! Commander's help for `cycles` (fork 4fdda779 src/bin/codegraph.ts:3160-3162).

use ::shared::PROGRAM_NAME;

/// The help text Commander prints for `cycles --help`.
pub(super) fn cycles_help() -> String {
    format!(
        "Usage: {PROGRAM_NAME} cycles [options] [path]\n\n\
         List circular imports between files (exits 1 when there are any)\n\n\
         Options:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n"
    )
}
