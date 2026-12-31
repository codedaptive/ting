// codechi:test zut
use super::test_support::{refs, run, CICS, WRITES};
use ::shared::EdgeKind;

/// Fork answer for `WRITES`: `TRANSID(WS-T)` and `PROGRAM(WS-T)` read `WS-T`'s `VALUE 'AB01'`.
#[test]
fn zut_a_data_name_reads_its_items_value() {
    let result = run("prog2.cbl", WRITES);
    let calls = refs(&result, EdgeKind::Calls);
    assert!(calls.contains(&("cics-transid:AB01", 20, 11, "P1")), "{calls:?}");
    assert!(calls.contains(&("AB01", 21, 11, "P1")), "{calls:?}");
}

/// Fork answer for `CICS`: the first item of the name decides, matched case-insensitively, and `WS-ID`'s first
/// item has no VALUE, so line 10 refers to nothing.
#[test]
fn zut_the_first_item_decides() {
    let result = run("t.cbl", CICS);
    let transids: Vec<_> = refs(&result, EdgeKind::Calls).into_iter().filter(|r| r.0.starts_with("cics-")).collect();
    assert_eq!(transids, [("cics-transid:NX01", 11, 11, "P1"), ("cics-transid:AB", 13, 11, "P1")]);
}
