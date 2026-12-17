// codechi:test zut
use super::test_support::{refs, run, WRITES};
use ::shared::EdgeKind;

/// Fork answer for `WRITES`: PERFORM THRU calls both labels; `CALL WS-T` (a data name) calls nothing; the CICS
/// references follow.
#[test]
fn zut_perform_thru_calls_both_and_a_dynamic_call_none() {
    let result = run("prog2.cbl", WRITES);
    assert_eq!(
        refs(&result, EdgeKind::Calls),
        [("P2", 18, 19, "P1"), ("P3", 18, 27, "P1"), ("cics-transid:AB01", 20, 11, "P1"), ("AB01", 21, 11, "P1")]
    );
}
