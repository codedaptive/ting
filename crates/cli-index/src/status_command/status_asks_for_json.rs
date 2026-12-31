use super::parse_status_args::parse_status_args;

pub(super) fn status_asks_for_json(args: &[String]) -> bool {
    parse_status_args(args).is_ok_and(|parsed| parsed.json)
}
