// codechi:test zit
//! Copybook fragments and SQL include extraction.
use super::cobol_support::{contains, extract, node, reference};
use ::shared::{EdgeKind, NodeKind};

#[test]
fn zit_cobol_sql_include_without_period() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SQLPROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       EXEC SQL INCLUDE SQLCA END-EXEC\n       01  WS-X PIC X.\n       PROCEDURE DIVISION.\n       P1.\n           GOBACK.\n";
    let result = extract("SQLPROG.cbl", source);
    let import = node(&result, NodeKind::Import, "SQLCA", 5, 5);
    assert_eq!(import.signature.as_deref(), Some("EXEC SQL INCLUDE SQLCA END-EXEC"));
    reference(&result, EdgeKind::Imports, "SQLCA", 5);
    node(&result, NodeKind::Variable, "WS-X", 6, 6);
    node(&result, NodeKind::Function, "P1", 8, 9);
}

#[test]
fn zit_cobol_explore_sql_include_precondition() {
    let source = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TESTPROG.\n       PROCEDURE DIVISION.\n       UP-INCLUDE-COPYBOOK SECTION.\n       UP-INCLUDE-COPYBOOK-10.\n           EXEC SQL INCLUDE MYCOPYBOOK END-EXEC.\n";
    let result = extract("explore.cbl", source);
    node(&result, NodeKind::Import, "MYCOPYBOOK", 6, 6);
    reference(&result, EdgeKind::Imports, "MYCOPYBOOK", 6);
}

#[test]
fn zit_cobol_data_copybook() {
    let source = "       01  ACCOUNT-RECORD.\n           05  ACCT-ID             PIC 9(11).\n           05  ACCT-CURR-BAL       PIC S9(10)V99.\n";
    let result = extract("CVACT01Y.cpy", source);
    let record = node(&result, NodeKind::Variable, "ACCOUNT-RECORD", 1, 3);
    let field = node(&result, NodeKind::Field, "ACCT-ID", 2, 2);
    node(&result, NodeKind::Field, "ACCT-CURR-BAL", 3, 3);
    contains(&result, record, field);
}

#[test]
fn zit_cobol_procedure_copybook() {
    let source = "       EDIT-DATE.\n           MOVE 1 TO WS-X\n           PERFORM VALIDATE-YEAR.\n       VALIDATE-YEAR.\n           CONTINUE.\n";
    let result = extract("CSUTLDPY.cpy", source);
    node(&result, NodeKind::Function, "EDIT-DATE", 1, 3);
    node(&result, NodeKind::Function, "VALIDATE-YEAR", 4, 5);
    reference(&result, EdgeKind::Calls, "VALIDATE-YEAR", 3);
}

#[test]
fn zit_cobol_filler_skipped() {
    let source = "       01  RECORD-A.\n           05 FILLER PIC X.\n           05 ITEM-A PIC X.\n";
    let result = extract("filler.cpy", source);
    node(&result, NodeKind::Field, "ITEM-A", 3, 3);
    assert!(!result.nodes.iter().any(|n| n.name == "FILLER"));
}
