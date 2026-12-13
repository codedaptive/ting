use cli_host_forms::commander_options;
use super::orphans_cli_args::OrphansCliArgs;
use super::orphans_options::{BASE, HELP, ORPHANS_OPTIONS, PATH};

pub fn parse_orphans_cli_args(args: &[String]) -> Result<Option<OrphansCliArgs>, String> {
    let mut parsed = OrphansCliArgs::default();
    for (declaration, value) in commander_options(&ORPHANS_OPTIONS.map(|(term, _)| term), "orphans", args)? {
        match declaration {
            HELP => return Ok(None),
            BASE => parsed.base = value,
            PATH => parsed.path = value,
            _ => parsed.json = true,
        }
    }
    Ok(Some(parsed))
}
