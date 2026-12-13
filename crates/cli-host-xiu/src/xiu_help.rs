use cli_host_forms::command_help;
use std::io::Write;

const OPTIONS: [(&str, &str); 3] = [
    (
        "-p, --path <path>",
        "Project path (default: the nearest indexed project at or above the current directory)",
    ),
    ("--json", "Output as JSON"),
    ("-h, --help", "display help for command"),
];

pub(crate) fn xiu_help(command: &str, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    command_help(command, &OPTIONS, out, err)
}
