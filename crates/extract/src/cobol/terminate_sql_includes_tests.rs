// codechi:test zut
use super::terminate_sql_includes;

#[test]
fn zut_a_period_is_appended_at_line_end() {
    assert_eq!(
        terminate_sql_includes("       EXEC SQL INCLUDE SQLCA END-EXEC\n       01  X PIC X.\n"),
        "       EXEC SQL INCLUDE SQLCA END-EXEC.\n       01  X PIC X.\n"
    );
    assert_eq!(terminate_sql_includes("000100 exec sql include m end-exec"), "000100 exec sql include m end-exec.");
}

#[test]
fn zut_the_blank_after_end_exec_becomes_the_period() {
    assert_eq!(
        terminate_sql_includes("       EXEC SQL INCLUDE SQLCA END-EXEC   X"),
        "       EXEC SQL INCLUDE SQLCA END-EXEC.  X"
    );
}

#[test]
fn zut_other_lines_are_left_alone() {
    for line in [
        "       EXEC SQL INCLUDE SQLCA END-EXEC .",
        "       EXEC SQL SELECT 1 END-EXEC",
        "EXEC SQL INCLUDE SQLCA END-EXEC",
        // A carriage return is neither a blank nor the line end the fork's expression ends on.
        "       EXEC SQL INCLUDE SQLCA END-EXEC\r",
        "       EXEC SQL INCLUDE SQLCA END-EXEC-X",
    ] {
        assert_eq!(terminate_sql_includes(line), line);
    }
}
