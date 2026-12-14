/// The runner's printed facts, one `key=value` line each.
struct BudgetFacts(String);

impl BudgetFacts {
    fn get(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.0
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }
}

/// Runs `fixtures/stop_budget_runner.mjs` against the real tool/stop_budget.mjs and returns its `key=value` lines.
fn budget_facts(mode: &str) -> BudgetFacts {
    let tests = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let output = std::process::Command::new("node")
        .arg(tests.join("cleanup/fixtures/stop_budget_runner.mjs"))
        .arg(tests.join("tool/stop_budget.mjs"))
        .arg(mode)
        .output()
        .expect("node runs");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("total="),
        "the budget runner did not finish {mode}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    BudgetFacts(stdout)
}

/// The production default stays 20 s on the default clock (the global performance.now), each call capped by its
/// argument, and an exhausted budget throws the message process_snapshot classifies as kind=deadline.
#[test]
fn stop_budget_defaults_to_twenty_seconds_on_performance_now_and_throws_once_exhausted() {
    let virtual_clock = budget_facts("virtual");
    let pins = [
        ("total", "20000"),
        ("capped", "2000"),
        ("explicit", "5000"),
        ("last", "1"),
        ("last_capped", "1"),
        ("under_one", "stop deadline exhausted"),
        ("expired", "stop deadline exhausted"),
    ];
    for (key, want) in pins {
        assert_eq!(
            virtual_clock.get(key),
            Some(want),
            "stop_budget() on the default clock: {key} is not {want}"
        );
    }
    let real = budget_facts("real");
    let total = real.get("total").and_then(|value| value.parse::<u64>().ok());
    // No lower bound: the remaining real-clock budget depends on host load; the exact 20000 is pinned on the
    // virtual clock above.
    assert!(
        matches!(total, Some(ms) if ms <= 20000),
        "stop_budget() on the real performance.now starts above 20000 ms or reads no total: {total:?}"
    );
    assert_eq!(
        real.get("capped"),
        Some("2000"),
        "a fresh real-clock budget does not cap a call at 2000 ms"
    );
}
