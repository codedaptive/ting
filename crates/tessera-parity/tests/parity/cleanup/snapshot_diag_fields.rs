//! Checks on the stop's failure line: a `key=value` field read from its token, the one-line bound, and the synthetic
//! secret check. A leaked marker is counted, never printed, and any text shown in a failure is redacted and cut short.
pub(super) const SECRET_HEADER: &str = "SNAPDIAG-SECRET-HEADER-7f3a";
pub(super) const SECRET_TAIL: &str = "SNAPDIAG-SECRET-TAIL-9c1d";
pub(super) const SECRET_STDERR: &str = "SNAPDIAG-SECRET-STDERR-2b8e";
pub(super) const SECRET_ENV: &str = "SNAPDIAG-SECRET-ENV-5d0f";

const SECRETS: [&str; 4] = [SECRET_HEADER, SECRET_TAIL, SECRET_STDERR, SECRET_ENV];
/// The whole failure line, its `fork: stop unproven:` prefix, any nested annotation and its terminating newline included.
const MAX_LINE: usize = 2048;
const SNIPPET: usize = 300;

/// The text with each synthetic secret replaced, cut to a short snippet for a failure message.
pub(super) fn snippet(text: &str) -> String {
    let redacted = SECRETS.iter().fold(text.to_string(), |text, secret| {
        text.replace(*secret, "<secret>")
    });
    redacted.chars().take(SNIPPET).collect()
}

pub(super) fn assert_no_secrets(stderr: &str) {
    let leaked = SECRETS
        .iter()
        .filter(|secret| stderr.contains(**secret))
        .count();
    assert!(
        leaked == 0,
        "the stop failure carries {leaked} synthetic secret marker(s): {}",
        snippet(stderr)
    );
}

pub(super) fn assert_one_bounded_line(stderr: &str) {
    let body = stderr.trim_end_matches('\n');
    assert!(
        !body.contains('\n') && stderr.len() <= MAX_LINE,
        "the stop failure is {} bytes on {} lines, not one line within {MAX_LINE} bytes with its newline: {}",
        stderr.len(),
        body.lines().count(),
        snippet(stderr)
    );
}

/// The value of the `key=value` token named `key`, ignoring the brackets and commas around it.
pub(super) fn field<'a>(stderr: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key}=");
    stderr.split_whitespace().find_map(|word| {
        word.trim_matches(|c: char| matches!(c, '[' | ']' | ',' | ';'))
            .strip_prefix(prefix.as_str())
    })
}

pub(super) fn assert_field(stderr: &str, key: &str, want: &str) {
    assert!(
        field(stderr, key) == Some(want),
        "the stop failure does not name {key}={want}: {}",
        snippet(stderr)
    );
}

/// The current invocation's synchronous exec-API interval is numeric and no longer than the whole lookup's.
pub(super) fn assert_timing(stderr: &str) {
    let number = |key: &str| field(stderr, key).and_then(|value| value.parse::<u64>().ok());
    let (child, lookup) = (number("child_elapsed_ms"), number("lookup_ms"));
    assert!(
        matches!((child, lookup), (Some(c), Some(l)) if c <= l),
        "the stop failure does not give the child's duration within the lookup's: {}",
        snippet(stderr)
    );
}
