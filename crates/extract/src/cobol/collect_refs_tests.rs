// codechi:test zut
use super::test_support::{refs, run};
use ::shared::EdgeKind;

/// Fork answer: a PERFORM inside an IF refers from the paragraph, while a COPY among the statements refers from the
/// scope (the module), not the paragraph.
#[test]
fn zut_statements_refer_from_the_paragraph_and_a_copy_from_the_scope() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. N.\n       PROCEDURE DIVISION.\n       P1.\n           IF X = 1\n              PERFORM P2\n           END-IF\n           COPY PROCBOOK.\n           .\n       P2.\n           EXIT.\n";
    let result = run("n.cbl", source);
    assert_eq!(refs(&result, EdgeKind::Calls), [("P2", 6, 22, "P1")]);
    assert_eq!(refs(&result, EdgeKind::Imports), [("PROCBOOK", 8, 11, "N")]);
}
