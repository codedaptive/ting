//! `parse_suspects_cli_args`: the `<program> suspects` argument parser, Commander 14's rules over the fork's option
//! declarations (fork resolution/extension.ts `registerSuspectsCommand`).

use cli_host_forms::commander_options;
use super::suspects_cli_args::SuspectsCliArgs;

/// The fork's declarations, and Commander's own help option; one ending in `>` takes a value.
const PATH: &str = "-p, --path <path>";
const JSON: &str = "--json";
const LIMIT: &str = "-l, --limit <n|all>";
const EDGES: &str = "-e, --edges <n>";
const HELP: &str = "-h, --help";

/// Reads the arguments after `suspects` by `commander_options`'s rules; a repeated option keeps its last value.
pub fn parse_suspects_cli_args(args: &[String]) -> Result<SuspectsCliArgs, String> {
    let mut parsed = SuspectsCliArgs::default();
    for (declaration, value) in commander_options(&[PATH, JSON, LIMIT, EDGES, HELP], "suspects", args)? {
        match declaration {
            PATH => parsed.path = value,
            LIMIT => parsed.limit = value,
            EDGES => parsed.edges = value,
            HELP => parsed.help = true,
            _ => parsed.json = true,
        }
    }
    Ok(parsed)
}
