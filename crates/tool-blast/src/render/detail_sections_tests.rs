// codechi:test zit
use super::detail_sections::detail_sections;
use crate::blast::AreaTests;
use crate::test_support::{area, hit, module, report};

#[test]
fn a_report_with_nothing_to_detail_has_no_sections() {
    assert!(detail_sections(&report(), 0).is_empty());
}

#[test]
fn dependents_open_with_the_all_symbols_summary() {
    let mut r = report();
    r.modules = vec![module(
        "lib",
        vec![hit("a", "lib/a.rs"), hit("b", "lib/a.rs")],
    )];
    assert_eq!(
        detail_sections(&r, 2),
        [
            "<details>",
            "<summary><strong>All 2 dependent symbols</strong>, grouped by area</summary>",
            "",
            "**lib** — 2 symbols in 1 file",
            "",
            "- `lib/a.rs:L1-L2` — a (calls, depth 1)",
            "- `lib/a.rs:L1-L2` — b (calls, depth 1)",
            "",
            "</details>",
        ]
    );
}

#[test]
fn sections_come_in_order_symbols_test_signal_test_suites() {
    let mut r = report();
    r.modules = vec![module("lib", vec![hit("a", "lib/a.rs")])];
    r.areas = vec![area("core", AreaTests::Na)];
    r.test_modules = vec![module("t", vec![hit("t", "tests/t.rs")])];
    let summaries: Vec<String> = detail_sections(&r, 1)
        .into_iter()
        .filter(|l| l.starts_with("<summary>"))
        .collect();
    assert_eq!(
        summaries,
        [
            "<summary><strong>All 1 dependent symbol</strong>, grouped by area</summary>",
            "<summary><strong>Test signal</strong> per changed area — 1 –</summary>",
            "<summary>1 test suite also references this code</summary>",
        ]
    );
}
