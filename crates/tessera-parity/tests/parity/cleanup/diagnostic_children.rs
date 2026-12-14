use super::*;

/// Two timeouts are the permitted retry and no more: the second attempt's timeout is the Error that escapes, unchanged,
/// with its own cause, and the annotation names that second child as the last one.
#[test]
fn association_second_timeout_escapes_unchanged_after_the_one_permitted_retry() {
    let run = run_case("timeout-twice");
    assert_script(
        &run,
        "X2",
        7,
        2,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:timeout:2000,B,B",
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some("C2"),
        "the escaping timeout lost its own cause"
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "timeout");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "SIGKILL");
    assert_field(annotation, "code", "ETIMEDOUT");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "2/2");
    assert_group(
        annotation,
        "current",
        [
            "2",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "2/2");
    assert_group(
        annotation,
        "last",
        [
            "2",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
}

/// A child that exits with status 1 is not retried and not masked: the same Error escapes with its status and cause,
/// and the annotation names that child as the current and last invocation.
#[test]
fn association_child_exit_escapes_unchanged_without_a_retry() {
    let run = run_case("exit-once");
    assert_script(&run, "X1", 4, 1, "B,K,B2000,X:exit1:2000,B,K,B");
    assert_eq!(
        run.get("thrown_cause"),
        Some("C1"),
        "the escaping exit lost its own cause"
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "exit");
    assert_field(annotation, "status", "1");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
}
