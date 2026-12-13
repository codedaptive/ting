//! Identity, error and diagnostic evidence for a single scripted lookup.
use super::{RevalRun, SECRET};

/// The room an annotation has on one 2048-byte stop line, as snapshot_diagnostics_tests counts it.
const ANNOTATION_MAX: usize = 1960;

pub(super) fn assert_result(run: &RevalRun, want: &str) {
    assert_eq!(
        run.get("result"),
        Some(want),
        "the lookup did not end as {want}"
    );
}

pub(super) fn assert_thrown(run: &RevalRun, want: &str, cause: &str) {
    assert_eq!(
        run.get("thrown"),
        Some(want),
        "the wrong Error escaped process_snapshot"
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some(cause),
        "the escaping Error lost or changed its cause"
    );
}

/// The ordered calls, the ps invocation count and the liveness probe count. No signal other than the probe is sent.
pub(super) fn assert_calls(run: &RevalRun, sequence: &str, exec: usize, alive: usize) {
    assert_eq!(
        run.get("sequence"),
        Some(sequence),
        "the scripted call sequence changed"
    );
    assert_eq!(
        run.get("exec_calls"),
        Some(exec.to_string().as_str()),
        "the ps invocation count changed"
    );
    assert_eq!(
        run.get("alive_calls"),
        Some(alive.to_string().as_str()),
        "the liveness probe count changed"
    );
    assert_eq!(
        run.get("nonzero_signals"),
        Some("0"),
        "a signal other than the liveness probe was sent"
    );
}

/// Each returned identity field came from the fresh pair. The runner compares each one with its own expected value.
pub(super) fn assert_fresh_identity(run: &RevalRun) {
    for key in [
        "stamp_from_fresh",
        "uid_from_fresh",
        "args_from_fresh",
        "env_from_fresh",
    ] {
        assert_eq!(
            run.get(key),
            Some("true"),
            "the returned identity field {key} did not come from the fresh pair"
        );
    }
}

pub(super) fn assert_annotation(run: &RevalRun, key: &str, want: &str) {
    let prefix = format!("{key}=");
    let found = run
        .annotation()
        .split_whitespace()
        .find_map(|word| word.strip_prefix(prefix.as_str()));
    assert_eq!(
        found,
        Some(want),
        "the annotation does not name {key}={want}"
    );
}

/// One invocation group, `current` or `last`: invocation, cap_ms, child_elapsed_ms, outcome, status, signal and code.
pub(super) fn assert_group(run: &RevalRun, prefix: &str, want: [&str; 7]) {
    let keys = [
        "invocation",
        "cap_ms",
        "child_elapsed_ms",
        "outcome",
        "status",
        "signal",
        "code",
    ];
    for (key, value) in keys.iter().zip(want) {
        assert_annotation(run, &format!("{prefix}_{key}"), value);
    }
}

/// The printed text carries no synthetic secret, and the annotation fits the room one stop line leaves for it.
pub(super) fn assert_safe(run: &RevalRun) {
    assert!(
        !run.text().contains(SECRET),
        "the runner printed the synthetic secret"
    );
    assert!(
        run.annotation().len() <= ANNOTATION_MAX,
        "the annotation is {} bytes, more than the {ANNOTATION_MAX} one stop line leaves room for",
        run.annotation().len()
    );
}

/// The original branded row Error escaped unchanged: unlabelled, with no cause, and with the row's own message shape.
pub(super) fn assert_original_row_error(run: &RevalRun) {
    assert_eq!(
        run.get("thrown"),
        Some("other"),
        "a different Error escaped instead of the original row Error"
    );
    assert_eq!(
        run.get("thrown_shape"),
        Some("unreadable-row"),
        "the escaping Error is not the unreadable-row Error"
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some("none"),
        "the original row Error gained a cause"
    );
}

/// The annotation names the post-signal probe's outcome as `probe=<want>`, the word right after the bare `code=` token,
/// and still fits one stop line with no secret.
pub(super) fn assert_probe(run: &RevalRun, want: &str) {
    assert_annotation(run, "probe", want);
    let words: Vec<&str> = run.annotation().split_whitespace().collect();
    let after_code = words
        .iter()
        .position(|word| word.starts_with("code="))
        .and_then(|at| words.get(at + 1));
    assert_eq!(
        after_code,
        Some(&format!("probe={want}").as_str()),
        "probe={want} is not the token right after code="
    );
    assert_safe(run);
}
