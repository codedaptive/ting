// codechi:test rit
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    let dir = ::shared::test_support::TempDir::new("diag-emit");
    let p = dir.join("a.jsonl");
    let d = ExploreDiagnostics::start(
        Some(p.to_str().unwrap()),
        "q",
        "/r",
        get_explore_output_budget(0),
        4,
        0,
    )
    .unwrap();
    d.emit(&serde_json::json!({"a":1}));
    assert_eq!(std::fs::read_to_string(p).unwrap(), "{\"a\":1}\n");
}
