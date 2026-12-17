// codechi:test zut
use super::test_support::{containment, refs, run, symbols, PROGRAM};
use ::shared::{EdgeKind, NodeKind};

/// Fork answer for `PROGRAM`: the module scopes the data items, the COPY and the sections.
#[test]
fn zut_a_program_is_a_module_over_its_divisions() {
    let result = run("prog.cbl", PROGRAM);
    assert_eq!(
        symbols(&result),
        [
            (NodeKind::Module, "TESTPROG", 1, 19),
            (NodeKind::Variable, "WS-TOTALS", 5, 7),
            (NodeKind::Field, "WS-COUNT", 6, 7),
            (NodeKind::Constant, "WS-DONE", 7, 7),
            (NodeKind::Variable, "WS-FLAG", 8, 8),
            (NodeKind::Import, "CVACT01Y", 9, 9),
            (NodeKind::Function, "MAIN-SECTION", 11, 19),
            (NodeKind::Function, "0000-MAIN", 12, 17),
            (NodeKind::Function, "9999-END", 18, 19),
        ]
    );
    assert_eq!(
        containment(&result),
        [
            ("prog.cbl", "TESTPROG"),
            ("TESTPROG", "WS-TOTALS"),
            ("WS-TOTALS", "WS-COUNT"),
            ("WS-COUNT", "WS-DONE"),
            ("TESTPROG", "WS-FLAG"),
            ("TESTPROG", "CVACT01Y"),
            ("TESTPROG", "MAIN-SECTION"),
            ("MAIN-SECTION", "0000-MAIN"),
            ("MAIN-SECTION", "9999-END"),
        ]
    );
}

/// Fork answer for a data copybook: its record description list is visited as data entries.
#[test]
fn zut_a_data_copybook_yields_its_record() {
    let source = "       01  R.\n           05  A PIC X.\n           05  B.\n               10  C PIC X.\n           05  D PIC X.\n";
    let result = run("data.cpy", source);
    assert_eq!(
        symbols(&result),
        [
            (NodeKind::Variable, "R", 1, 5),
            (NodeKind::Field, "A", 2, 2),
            (NodeKind::Field, "B", 3, 4),
            (NodeKind::Field, "C", 4, 4),
            (NodeKind::Field, "D", 5, 5),
        ]
    );
}

/// Fork answer for a procedure copybook: paragraphs walked flat under the file.
#[test]
fn zut_a_procedure_copybook_yields_its_paragraphs() {
    let source = "       EDIT-DATE.\n           MOVE 1 TO WS-X\n           PERFORM VALIDATE-YEAR.\n       VALIDATE-YEAR.\n           CONTINUE.\n";
    let result = run("proc.cpy", source);
    assert_eq!(
        symbols(&result),
        [(NodeKind::Function, "EDIT-DATE", 1, 3), (NodeKind::Function, "VALIDATE-YEAR", 4, 5)]
    );
    assert_eq!(refs(&result, EdgeKind::Calls), [("VALIDATE-YEAR", 3, 19, "EDIT-DATE")]);
    assert_eq!(refs(&result, EdgeKind::References), [("WS-X", 2, 21, "EDIT-DATE")]);
}

/// Fork answer for a free-format program with an unterminated SQL include: lines kept, columns shifted by 7.
#[test]
fn zut_a_free_format_program_is_shifted_and_its_include_terminated() {
    let source = "IDENTIFICATION DIVISION.\nPROGRAM-ID. FREEPROG.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\nEXEC SQL INCLUDE SQLCA END-EXEC\n01 WS-X PIC X.\nPROCEDURE DIVISION.\nDO-WORK.\n    MOVE 'A' TO WS-X.\n";
    let result = run("free.cbl", source);
    assert_eq!(
        symbols(&result),
        [
            (NodeKind::Module, "FREEPROG", 1, 9),
            (NodeKind::Import, "SQLCA", 5, 5),
            (NodeKind::Variable, "WS-X", 6, 6),
            (NodeKind::Function, "DO-WORK", 8, 9),
        ]
    );
    assert_eq!(refs(&result, EdgeKind::Imports), [("SQLCA", 5, 7, "FREEPROG")]);
    assert_eq!(refs(&result, EdgeKind::References), [("WS-X", 9, 23, "DO-WORK")]);
}
