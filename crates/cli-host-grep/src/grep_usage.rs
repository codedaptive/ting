//! `grep_usage`: the `<program> grep` usage text (fork grep-command.ts `GREP_USAGE`).

use ::shared::PROGRAM_NAME;

/// The two usage lines, each ending in a newline, printed after any argument error.
pub(crate) fn grep_usage() -> String {
    format!(
        "usage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] \
         [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched \
         calls out of the in-edge counts)\n"
    )
}
