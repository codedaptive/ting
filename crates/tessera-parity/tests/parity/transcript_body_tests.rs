use crate::transcript_body::transcript_body;

fn body(text: &str) -> Vec<&str> {
    transcript_body(text).collect()
}

fn transcript_body_rows() {
    crate::cases::check(1, [
        ("transcript_body_stops_at_stderr",
            ("a: yes\n--- stderr ---\nb: yes\n", vec!["a: yes"])),
        ("transcript_body_stops_at_exit",
            ("== step\nanswer\n--- exit 3 ---\nlater\n", vec!["== step", "answer"])),
        ("transcript_body_keeps_lines_that_only_look_like_a_tail",
            ("--- not a tail\nx ---\nlast\n", vec!["--- not a tail", "x ---", "last"])),
        ("transcript_body_without_tail_returns_all_lines",
            ("one\ntwo\nthree\n", vec!["one", "two", "three"])),
    ], |(text, expected)| {
        assert_eq!(body(text), expected);
    });
}

case_table! { transcript_body_rows, }
