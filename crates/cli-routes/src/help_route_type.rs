//! `HelpRoute`: what a help word asks for; `help_route` reads it from the command line.

/// What a help word asks for: the program help, or one command's own help.
#[derive(Debug, PartialEq, Eq)]
pub enum HelpRoute<'a> {
    /// `--help`, `-h` or a bare `help`: `cli_support_help::program_help()` on stdout, exit 0, or 1 when stdout refuses the write.
    Program,
    /// `help <cmd>`: `<cmd> --help`, as commander's help command dispatches it (an unknown `<cmd>` is the unknown
    /// command error).
    Command(&'a str),
}
