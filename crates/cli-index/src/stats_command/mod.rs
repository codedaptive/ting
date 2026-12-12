mod parse_stats_args;
mod stats_cli_command;
mod stats_command;
mod stats_from;

use parse_stats_args::parse_stats_args;
pub use stats_cli_command::StatsCliCommand;
pub use stats_command::stats_command;
use stats_from::stats_from;

fn help() -> String {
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

#[cfg(test)]
mod parse_stats_args_tests;
#[cfg(test)]
mod stats_cli_command_tests;
#[cfg(test)]
mod stats_command_tests;
#[cfg(test)]
mod stats_from_tests;
