use super::nav_command_form;
use super::support::parse_nav_args;

pub(super) fn nav_asks_for_json(command: &str, args: &[String]) -> bool {
    let Some((declarations, positional_limit, _)) = nav_command_form(command) else {
        return false;
    };
    parse_nav_args(command, args, declarations, positional_limit)
        .is_ok_and(|parsed| parsed.options.contains_key("--json"))
}
