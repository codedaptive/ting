//! `grep_usage`: the `<program> grep` usage text (fork grep-command.ts `GREP_USAGE`).

use ::shared::PROGRAM_NAME;

pub(crate) fn grep_usage() -> String {
    format!(
        "usage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] \
         [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched \
         edges out of the in-edge counts)\n"
    )
}
