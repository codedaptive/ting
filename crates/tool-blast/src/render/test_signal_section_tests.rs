// codechi:test zit
use super::test_signal_section::test_signal_section;
use crate::blast::AreaTests;
use crate::test_support::area;

#[test]
fn summary_counts_each_state_and_each_area_says_its_bits() {
    let mut changed = area("A", AreaTests::Changed);
    changed.behavioural = 2;
    changed.reached = 1;
    changed.test_files = vec!["t/a_test.go".into(), "t/b_test.go".into()];
    changed.changed_test_files = vec!["t/a_test.go".into()];
    changed.unreached = vec!["g".into()];
    let mut stale = area("C", AreaTests::Stale);
    stale.behavioural = 1;
    stale.reached = 1;
    stale.test_files = vec!["t/c.rs".into(), "t/d.rs".into()];
    let mut untested = area("D", AreaTests::Untested);
    untested.behavioural = 1;
    untested.unreached = vec!["h".into()];
    let na = area("B", AreaTests::Na);
    assert_eq!(test_signal_section(&[changed, stale, untested, na]), [
        "<details>",
        "<summary><strong>Test signal</strong> per changed area — 1 ✓ · 1 ⚠ · 1 ✗ · 1 –</summary>",
        "",
        "_Reached = a node under a test path has a resolved edge into the changed symbol. It undercounts anything called indirectly — through a CLI, a spawned process or a dynamic import — so read a low ratio as “look here”, never as a coverage gate._",
        "",
        "- ✓ **A** — 1 of 2 reached · 1 test file changed here: `t/a_test.go`",
        "  - not reached: `g`",
        "- ⚠ **C** — 1 of 1 reached · 2 test files reach it, none changed here",
        "- ✗ **D** — 0 of 1 reached · no test file reaches it",
        "  - not reached: `h`",
        "- – **B** — no function, method, class or component changed here",
        "",
        "</details>",
    ]);
}

#[test]
fn absent_states_are_left_out_of_the_summary_and_one_test_file_reaches() {
    let mut stale = area("C", AreaTests::Stale);
    stale.test_files = vec!["t/c.rs".into()];
    let lines = test_signal_section(&[stale]);
    assert_eq!(
        lines[1],
        "<summary><strong>Test signal</strong> per changed area — 1 ⚠</summary>"
    );
    assert_eq!(
        lines[5],
        "- ⚠ **C** — 1 test file reaches it, none changed here"
    );
}
