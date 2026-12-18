use super::parse_context_command::parse_context_command;
use ::cli_support::ASCII_GLYPHS;
use std::io::sink;

pub(super) fn context_asks_for_json(args: &[String]) -> bool {
    parse_context_command(args, &ASCII_GLYPHS, &mut sink(), &mut sink()).is_ok_and(|parsed| parsed.json)
}
