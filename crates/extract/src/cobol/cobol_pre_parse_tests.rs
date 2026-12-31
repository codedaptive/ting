// codechi:test zut
use super::cobol_pre_parse;

#[test]
fn zut_free_format_gains_the_wide_marker_and_a_seven_space_shift() {
    assert_eq!(
        cobol_pre_parse("IDENTIFICATION DIVISION.\nPROGRAM-ID. X.\n\nP.\n"),
        "CGWIDE IDENTIFICATION DIVISION.\n       PROGRAM-ID. X.\n\n       P.\n"
    );
}

#[test]
fn zut_a_marker_indented_less_than_seven_is_free_format() {
    assert_eq!(cobol_pre_parse("      PROGRAM-ID. X."), "CGWIDE       PROGRAM-ID. X.");
    assert_eq!(cobol_pre_parse("01 WS-A PIC X.\n05 B PIC X."), "CGWIDE 01 WS-A PIC X.\n       05 B PIC X.");
    assert_eq!(cobol_pre_parse("id division.\r\nP.\r\n"), "CGWIDE id division.\r\n       P.\r\n");
}

#[test]
fn zut_fixed_and_sequence_numbered_files_are_not_shifted() {
    let fixed = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. X.\n";
    assert_eq!(cobol_pre_parse(fixed), fixed);
    let numbered = "000100 IDENTIFICATION DIVISION.\n000200 PROGRAM-ID. X.\n";
    assert_eq!(cobol_pre_parse(numbered), numbered);
    // No marker at all: a procedure copybook stays as written.
    let copybook = "P.\n    DISPLAY 'X'.\n";
    assert_eq!(cobol_pre_parse(copybook), copybook);
}

#[test]
fn zut_includes_are_terminated_after_the_shift() {
    assert_eq!(
        cobol_pre_parse("IDENTIFICATION DIVISION.\nEXEC SQL INCLUDE X END-EXEC\n"),
        "CGWIDE IDENTIFICATION DIVISION.\n       EXEC SQL INCLUDE X END-EXEC.\n"
    );
}
