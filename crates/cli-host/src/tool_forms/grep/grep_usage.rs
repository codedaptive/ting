use ::shared::PROGRAM_NAME;

pub(crate) fn grep_usage() -> String {
    format!(
        "usage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [--limit <n>] \
         [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched \
         calls out of the in-edge counts)\n"
    )
}
