use super::parse_checkpoint_args::parse_checkpoint_args;

pub(super) fn checkpoint_asks_for_json(args: &[String]) -> bool {
    parse_checkpoint_args(args).is_ok_and(|parsed| parsed.json)
}
