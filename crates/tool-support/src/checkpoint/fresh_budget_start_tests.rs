// codechi:test zut
use super::FreshBudget;
use std::time::Duration;

#[test]
fn zut_fresh_budget_start() {
    let budget = FreshBudget::start(5_000);
    let left = budget.left();
    assert_eq!(budget.total_ms, 5_000);
    assert!(
        left > Duration::ZERO && left <= Duration::from_millis(5_000),
        "{left:?}"
    );
}
