use crate::done::completeness::{completeness_stream, read_done_answer};

fn zut_completeness_stream() {
    let text = "a/test.swift\nb/test.swift\n--- stderr ---\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n";
    for (case, row, expected_lines, expected_offset) in [
        ("quiet: stderr, after stdout and the stderr marker", "cli\taffected/q.cli-quiet\taffected\tf\t-q", vec!["Complete.", "Index: abc write 1"], 3),
        ("otherwise stdout, from the first line", "cli\taffected/q.cli-text\taffected\tf", vec!["a/test.swift", "b/test.swift"], 0),
    ] {
        let answer = read_done_answer(row, text).unwrap();
        let (lines, offset) = completeness_stream(&answer);
        assert_eq!((lines.to_vec(), offset), (expected_lines.iter().map(|l| l.to_string()).collect(), expected_offset), "{case}");
    }
}

case_table! {
    zut_completeness_stream,
}
