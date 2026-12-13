//! `says_test_double`: does a text name a test double?

/// Whether a text says fake, mock, mocked, stub, dummy or spy as a whole word, case aside (fork `TEST_DOUBLE_OWNER`,
/// `/\b(?:fake|mock|mocked|stub|dummy|spy)\b/i`).
pub(crate) fn says_test_double(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|w| {
            matches!(
                w.to_ascii_lowercase().as_str(),
                "fake" | "mock" | "mocked" | "stub" | "dummy" | "spy"
            )
        })
}
