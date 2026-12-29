// codechi:test zut
use super::FreshBudget;
use std::time::{Duration, Instant};

#[test]
fn zut_fresh_budget_left() {
    let now = Instant::now();
    let cases = [
        (
            "spent",
            FreshBudget {
                started: now.checked_sub(Duration::from_secs(2)).unwrap(),
                total_ms: 1_000,
            },
            Duration::ZERO,
            false,
        ),
        (
            "partly spent",
            FreshBudget {
                started: now.checked_sub(Duration::from_millis(300)).unwrap(),
                total_ms: 10_000,
            },
            Duration::from_millis(9_700),
            true,
        ),
        (
            "started now",
            FreshBudget::start(5_000),
            Duration::from_millis(5_000),
            true,
        ),
    ];
    for (name, budget, maximum, positive) in cases {
        let left = budget.left();
        assert!(left <= maximum, "{name}: {left:?}");
        assert_eq!(left > Duration::ZERO, positive, "{name}: {left:?}");
        if name == "started now" {
            assert_eq!(budget.total_ms, 5_000);
        }
    }
}
