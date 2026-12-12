pub(super) fn stats_help() -> String {
    use shared::PROGRAM_NAME;
    format!(
        "Usage: {PROGRAM_NAME} stats [options]\n\n\
         Sum the tokens-saved estimates recorded in ~/.local/state/ccting/savings.jsonl\n\n\
         Estimates count characters / 4 of the files an answer replaced reading, less the answer itself.\n\
         The savings_line switch controls display, not recording.\n\n\
         Options:\n  \
         --since <duration>  Report the last <n>d or <n>h (default: 7d)\n  \
         -j, --json          Output as JSON\n  \
         -h, --help          display help for command\n"
    )
}
