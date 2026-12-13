//! The snapshot diag retry rule accepts a retry only with the complete cap evidence and no signal records.
use super::snapshot_diag_attempt::answered_attempt;
use crate::test_dir::TestDir;

const FIRST: &str = "invocation=1 kind=timeout cap_ms=10000 code=ETIMEDOUT signal=SIGKILL";
const SECOND: &str = "invocation=2 kind=exit cap_ms=10000 code=none signal=none";

fn trace(first: &str, second: &str) -> String {
    format!("{first}\n{second}\n")
}

/// A signal, a short cap or an incomplete trace rules out the retry.
fn retry_evidence() {
    let short = FIRST.replace("10000", "2000");
    let rows = [
        ("short cap", (trace(&short, SECOND), 2000, None, 2)),
        ("full cap", (trace(FIRST, SECOND), 10000, None, 2)),
        ("success", (trace(FIRST, &SECOND.replace("exit", "success")), 10000, None, 2)),
        ("server terminated", (trace(FIRST, SECOND), 10000, Some("server.term"), 1)),
        ("builder terminated", (trace(FIRST, SECOND), 10000, Some("builder.term"), 1)),
        ("below cap", (trace(&short, SECOND), 10000, None, 1)),
        ("exit", (trace(&FIRST.replace("timeout", "exit"), SECOND), 10000, None, 1)),
        ("missing code", (trace(&FIRST.replace(" code=ETIMEDOUT", ""), SECOND), 10000, None, 1)),
        ("other code", (trace(&FIRST.replace("ETIMEDOUT", "EIO"), SECOND), 10000, None, 1)),
        ("wrong signal", (trace(&FIRST.replace("SIGKILL", "SIGTERM"), SECOND), 10000, None, 1)),
        ("second timeout", (trace(FIRST, &FIRST.replace("invocation=1", "invocation=2")), 10000, None, 1)),
        ("one line", (FIRST.to_owned(), 10000, None, 1)),
        ("three lines", (format!("{FIRST}\n{SECOND}\n{SECOND}\n"), 10000, None, 1)),
        ("empty", (String::new(), 10000, None, 1)),
        ("reordered tokens", (trace("signal=SIGKILL\tcode=ETIMEDOUT  cap_ms=10000 kind=timeout invocation=1", SECOND), 10000, None, 2)),
        ("partial token", (trace(&FIRST.replace("10000", "100000"), SECOND), 10000, None, 1)),
    ];
    crate::cases::check(1, rows, |(text, cap, mark, expected)| {
        let state = TestDir::new("snapshot-diag-attempt");
        if let Some(file) = mark {
            std::fs::write(state.path.join(file), "").unwrap();
        }
        assert_eq!(answered_attempt(&text, &state.path, cap), expected);
    });
}

case_table! { retry_evidence, }
