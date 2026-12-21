// codechi:test zit

use super::builder_test_support::idle_shared;
use super::fail_open_in::fail_open_in;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;

#[test]
fn fail_open_in_records_only_the_applicable_failure() {
    let cases = [
        ("matching", Some(2), true, HoldPhase::Failed("open failed".into()), Some("open failed")),
        ("matching_plain", Some(2), false, HoldPhase::Failed("open failed".into()), None),
        ("newer_hold", Some(1), true, HoldPhase::Opening, None),
        ("no_generation_overlay", None, true, HoldPhase::Opening, Some("open failed")),
        ("no_generation_plain", None, false, HoldPhase::Opening, None),
    ];
    let mut failures = Vec::new();
    for (name, generation, overlay, phase, failure) in cases {
        let result = std::panic::catch_unwind(|| {
            let (shared, _recorded) = idle_shared(name);
            let key = HoldKey { root: "/root".into(), folder: None };
            let mut state = shared.lock();
            state.holds.insert(key.clone(), Hold::opening(2));
            fail_open_in(&mut state, &key, generation, overlay, "open failed");
            let hold = state.holds.get(&key).unwrap();
            assert_eq!(hold.generation, 2, "{name}");
            assert_eq!(hold.phase, phase, "{name}");
            assert_eq!(state.layer_failures.get(&key).map(String::as_str), failure, "{name}");
        });
        if result.is_err() {
            failures.push(name);
        }
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
