//! `help_route`: what the program-help words ask for.

use super::help_route_type::HelpRoute;

/// The help `command` with `args` asks for, or `None` for a word that is not a help word. Only the first word counts:
/// `node --help` is `node`'s own help, not this route.
pub fn help_route<'a>(command: &str, args: &'a [String]) -> Option<HelpRoute<'a>> {
    match command {
        "--help" | "-h" => Some(HelpRoute::Program),
        "help" => Some(args.first().map_or(HelpRoute::Program, |name| HelpRoute::Command(name.as_str()))),
        _ => None,
    }
}
