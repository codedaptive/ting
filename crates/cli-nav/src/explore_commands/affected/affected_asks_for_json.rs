use super::parse_affected_command::parse_affected_command;
use ::cli_support::ASCII_GLYPHS;
use std::io::sink;

pub(super) fn affected_asks_for_json(args: &[String]) -> bool {
    parse_affected_command(args, &ASCII_GLYPHS, &mut sink(), &mut sink())
        .is_ok_and(|parsed| parsed.options.contains_key("--json"))
}
