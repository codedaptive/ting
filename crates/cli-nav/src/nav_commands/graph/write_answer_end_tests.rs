// codechi:test zut
//! The answer, exactly one blank line, then the end lines, whatever newlines the answer ends with.

use super::write_answer_end;

#[test]
fn zut_write_answer_end() {
    let end = "Complete.\nIndex: abc write 3\n";
    let rows = [
        ("the fork's answer ending in a blank line", "\nCallers of \"t\" (1):\n\nfunction t\n\n"),
        ("a single line ending in one newline", "i Symbol \"t\" not found\n"),
        ("no newline at all", "i Symbol \"t\" not found"),
    ];
    let expected = [
        "\nCallers of \"t\" (1):\n\nfunction t\n\nComplete.\nIndex: abc write 3\n",
        "i Symbol \"t\" not found\n\nComplete.\nIndex: abc write 3\n",
        "i Symbol \"t\" not found\n\nComplete.\nIndex: abc write 3\n",
    ];
    for ((case, answer), expected) in rows.into_iter().zip(expected) {
        let mut out = Vec::new();
        write_answer_end(answer, end, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{case}");
    }
}
