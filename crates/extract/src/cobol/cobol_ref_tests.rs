// codechi:test zut
use super::test_support::{refs, run, PROGRAM};
use ::shared::EdgeKind;

/// Fork answer for `PROGRAM`: references come from the open paragraph, which is not the scope-stack top (the
/// section is), and the stack is left as it was (the next paragraph is still contained by the section).
#[test]
fn zut_references_come_from_the_given_node() {
    let result = run("prog.cbl", PROGRAM);
    assert_eq!(
        refs(&result, EdgeKind::Calls),
        [("1000-INIT", 13, 19, "0000-MAIN"), ("CBACT01C", 14, 16, "0000-MAIN"), ("9999-END", 16, 17, "0000-MAIN")]
    );
    assert!(super::test_support::containment(&result).contains(&("MAIN-SECTION", "9999-END")));
}
