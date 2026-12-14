use super::*;

/// A successful ps child is followed by two budget failures: the post-exec check throws one Error and the catch's check
/// throws a different one, which wins. The success stays recorded as the last child's outcome.
#[test]
fn association_post_exec_and_catch_deadlines_keep_the_successful_child_and_the_catch_error() {
    let run = run_case("success-then-post-and-catch");
    assert_script(&run, "B", 5, 1, "B,K,B2000,X:success:2000,B!A,B!B,B!B");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
}

/// A child that exits with status 1 is superseded by the catch's deadline: the deadline is the Error that escapes, and
/// the exit stays the recorded outcome of the child that ran.
#[test]
fn association_catch_deadline_supersedes_a_child_exit_and_keeps_the_exit_as_its_outcome() {
    let run = run_case("exit-then-catch-deadline");
    assert_script(&run, "D", 4, 1, "B,K,B2000,X:exit1:2000,B!D,B!D");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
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

/// A child that times out is superseded by the catch's deadline: the deadline escapes, and the timeout with its code
/// and signal stays the recorded outcome of the child that ran.
#[test]
fn association_catch_deadline_supersedes_a_child_timeout_and_keeps_the_timeout_as_its_outcome() {
    let run = run_case("timeout-then-catch-deadline");
    assert_script(&run, "D", 4, 1, "B,K,B2000,X:timeout:2000,B!D,B!D");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
}
