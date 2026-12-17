// codechi:test zut
use super::test_support::{refs, run, PROGRAM};
use ::shared::EdgeKind;

/// Fork answer for `PROGRAM`: the COPY after the data items refers from the open scope, the program's module.
#[test]
fn zut_a_copy_refers_from_the_open_scope() {
    let result = run("prog.cbl", PROGRAM);
    assert_eq!(refs(&result, EdgeKind::Imports), [("CVACT01Y", 9, 7, "TESTPROG")]);
}
