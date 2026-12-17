// codechi:test zut
use super::test_support::{refs, run, PROGRAM, WRITES};
use ::shared::EdgeKind;

/// Fork answer for `WRITES`: ADD's `to` and `giving`, SUBTRACT's `giving` (not `from`) or else `from`,
/// COMPUTE's subscripted target, a MOVE inside IF, and a MOVE with EIBRESP and SQLCODE skipped.
#[test]
fn zut_write_targets_are_references() {
    let result = run("prog2.cbl", WRITES);
    assert_eq!(
        refs(&result, EdgeKind::References),
        [
            ("WS-A", 14, 20, "P1"),
            ("WS-B", 14, 32, "P1"),
            ("WS-C", 15, 39, "P1"),
            ("WS-D", 16, 27, "P1"),
            ("WS-E", 17, 19, "P1"),
            ("WS-G", 22, 33, "P1"),
            ("WS-H", 23, 37, "P1"),
        ]
    );
}

/// Fork answer for `PROGRAM`: `MOVE WS-A(1) TO WS-B OF WS-C` writes WS-B, the qualified target's first word.
#[test]
fn zut_a_qualified_target_writes_its_first_word() {
    let result = run("prog.cbl", PROGRAM);
    assert_eq!(refs(&result, EdgeKind::References), [("WS-B", 15, 27, "0000-MAIN")]);
}
