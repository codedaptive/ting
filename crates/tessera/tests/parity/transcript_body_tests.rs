// codechi:test zut
use crate::transcript_body::transcript_body;

fn body(text: &str) -> Vec<&str> {
    transcript_body(text).collect()
}

#[test]
fn transcript_body_stops_at_stderr() {
    assert_eq!(body("a: yes\n--- stderr ---\nb: yes\n"), vec!["a: yes"]);
}

#[test]
fn transcript_body_stops_at_exit() {
    assert_eq!(body("== step\nanswer\n--- exit 3 ---\nlater\n"), vec!["== step", "answer"]);
}

#[test]
fn transcript_body_keeps_lines_that_only_look_like_a_tail() {
    assert_eq!(
        body("--- not a tail\nx ---\nlast\n"),
        vec!["--- not a tail", "x ---", "last"]
    );
}

#[test]
fn transcript_body_without_tail_returns_all_lines() {
    assert_eq!(body("one\ntwo\nthree\n"), vec!["one", "two", "three"]);
}
