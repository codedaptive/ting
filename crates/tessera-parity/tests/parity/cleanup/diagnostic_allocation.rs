use super::*;

/// Allocation runs out in the second observation of one attempt. That observation entered no child, so it names no
/// current invocation; the first observation's child is the last one, with its cap, measured interval and success.
#[test]
fn association_allocation_exhaustion_after_a_first_observation_keeps_the_last_child_and_names_no_current_one(
) {
    let run = run_case("alloc-after-first");
    assert_script(
        &run,
        "E",
        6,
        1,
        "B,K,B2000,X:success:2000,B,B2000!E,B!E,B!E",
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "second");
    assert_field(annotation, "attempt", "1/2");
    assert_group(annotation, "current", ["none"; 7]);
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}

/// The first attempt's child times out and is retried; the retry's liveness check is the exhausted question. The
/// timed-out child stays the last one, and the liveness observation names no current invocation.
#[test]
fn association_liveness_exhaustion_after_a_timed_out_first_attempt_keeps_that_child() {
    let run = run_case("timeout-then-liveness");
    assert_script(&run, "E", 5, 1, "B,K,B2000,X:timeout:2000,B,B!E,B!E");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "liveness");
    assert_field(annotation, "attempt", "2/2");
    assert_group(annotation, "current", ["none"; 7]);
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
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}

/// The retry's allocation runs out after its liveness check passed: the retry names no current invocation, and the
/// first attempt's timed-out child remains the last one.
#[test]
fn association_allocation_exhaustion_after_a_timed_out_first_attempt_keeps_that_child() {
    let run = run_case("timeout-then-allocation");
    assert_script(
        &run,
        "E",
        7,
        1,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000!E,B!E,B!E",
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "2/2");
    assert_group(annotation, "current", ["none"; 7]);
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
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}
