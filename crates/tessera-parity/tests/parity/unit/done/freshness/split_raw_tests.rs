use crate::done::freshness::{split_raw, RawAnswer};

fn lines(text: &[&str]) -> Vec<String> {
    text.iter().map(|line| line.to_string()).collect()
}

fn zut_split_raw() {
    for (case, text, expected) in [
        (
            "stdout only",
            "a\nb\n--- exit 0 ---\n",
            RawAnswer { stdout: lines(&["a", "b"]), stderr: vec![], stderr_line: 3 },
        ),
        (
            "stdout and stderr",
            "a\n--- stderr ---\nnote\nIndex: no revision write 0\n--- exit 0 ---\n",
            RawAnswer {
                stdout: lines(&["a"]),
                stderr: lines(&["note", "Index: no revision write 0"]),
                stderr_line: 3,
            },
        ),
        (
            "empty stdout, stderr only",
            "--- stderr ---\nNo matches\n--- exit 0 ---\n",
            RawAnswer { stdout: vec![], stderr: lines(&["No matches"]), stderr_line: 2 },
        ),
        (
            "no exit marker",
            "a\n",
            RawAnswer { stdout: lines(&["a"]), stderr: vec![], stderr_line: 2 },
        ),
    ] {
        assert_eq!(split_raw(text), expected, "{case}");
    }
}

case_table! {
    zut_split_raw,
}
