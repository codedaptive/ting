// codechi:test zut
use super::parse_timeout_message;

#[test]
fn names_the_budget_in_milliseconds() {
    for (budget_ms, expected) in [(0, "Parse timed out after 0ms"), (10000, "Parse timed out after 10000ms")] {
        assert_eq!(parse_timeout_message(budget_ms), expected, "budget {budget_ms}");
    }
}
