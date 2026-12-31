// codechi:test rit
//! Data writes and CICS references.
use super::cobol_support::{extract, reference};
use ::shared::{EdgeKind, ReferenceKind};

#[test]
fn zit_cobol_write_sites_and_special_registers() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. WRITEREF.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TOTAL PIC S9(7)V99.\n       01  WS-COUNT PIC 9(4).\n       PROCEDURE DIVISION.\n       P1.\n           MOVE ZERO TO WS-TOTAL\n           ADD 1 TO WS-COUNT\n           COMPUTE WS-TOTAL = WS-TOTAL + 1\n           SUBTRACT 1 FROM WS-COUNT\n           MOVE 1 TO RETURN-CODE.\n";
    let result = extract("WRITEREF.cbl", source);
    for (name, line) in [("WS-TOTAL", 9), ("WS-COUNT", 10), ("WS-TOTAL", 11), ("WS-COUNT", 12)] {
        reference(&result, EdgeKind::References, name, line);
    }
    assert!(!result.unresolved_references.iter().any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References) && r.reference_name == "RETURN-CODE"));
}

#[test]
fn zit_cobol_cics_transid_literal_and_value() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TXPROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TRANID PIC X(04) VALUE 'CB00'.\n       PROCEDURE DIVISION.\n       P1.\n           EXEC CICS RETURN TRANSID('CC00') COMMAREA(WS-X) END-EXEC\n           .\n       P2.\n           EXEC CICS RETURN TRANSID(WS-TRANID) END-EXEC\n           .\n       P3.\n           EXEC CICS XCTL PROGRAM(WS-UNKNOWN-VAR) END-EXEC\n           .\n";
    let result = extract("TXPROG.cbl", source);
    reference(&result, EdgeKind::Calls, "cics-transid:CC00", 8);
    reference(&result, EdgeKind::Calls, "cics-transid:CB00", 11);
    assert!(!result.unresolved_references.iter().any(|r| r.reference_name == "WS-UNKNOWN-VAR"));
    assert_eq!(result.unresolved_references.iter().filter(|r| r.reference_name.starts_with("cics-transid:")).count(), 2);
}

#[test]
fn zit_cobol_cics_xctl_literal_program() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. XPROG.\n       PROCEDURE DIVISION.\n       P1.\n           EXEC CICS XCTL PROGRAM('NEXT') END-EXEC.\n";
    let result = extract("xctl.cbl", source);
    reference(&result, EdgeKind::Calls, "NEXT", 5);
}
