// codechi:test zut
use super::REQUEST_PARSE_BUDGET_MS;

#[test]
fn the_request_budget_is_three_seconds() {
    assert_eq!(REQUEST_PARSE_BUDGET_MS, 3000);
}
