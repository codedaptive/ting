//! require_compared: a harness step fails only when it compared nothing.
use crate::require_compared::require_compared;

fn zut_require_compared_fails_only_when_nothing_was_compared() {
    let mut failures = Vec::new();
    for (count, what, want) in [
        (0, "no answers in either set", Err("nothing was compared: no answers in either set".to_string())),
        (1, "no answers in either set", Ok(())),
        (3, "no .txt scenario in left", Ok(())),
    ] {
        let got = require_compared(count, what);
        if got != want {
            failures.push(format!("{count}, {what}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

case_table! {
    zut_require_compared_fails_only_when_nothing_was_compared,
}
