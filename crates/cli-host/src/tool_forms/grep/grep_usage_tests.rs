// codechi:test rit
use super::grep_usage::grep_usage;
use shared::PROGRAM_NAME;

#[test]
fn zut_usage_is_the_two_contract_lines() {
    assert_eq!(grep_usage(), format!("usage: {PROGRAM_NAME} grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [--limit <n>] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n"));
}
