//! Fixture, result, ps count, probe count, ordered calls and additional evidence.
//! The probe outcome is checked on the same invocation as the original row error.
use self::Fact::*;

#[derive(Clone, Copy)]
pub(super) enum Fact {
    Fresh,
    Original,
    Thrown(&'static str, &'static str),
    Field(&'static str, &'static str),
    Annotation(&'static str, &'static str),
    Group(&'static str, [&'static str; 7]),
    Probe(&'static str),
}

type Row = (&'static str, usize, usize, &'static str, &'static [Fact]);

pub(super) const ROWS: &[(&str, Row)] = &[
    // The unmatched row carried a decoy identity. The lookup discards it, takes two fresh coherent observations on the one
    // retry, and returns only their identity. Calls: att1 [K, ps unmatched]; att2 [K, ps, ps].
    ("lower-then-fresh", ("live", 3, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        &[Fresh])),
    // The same discard and fresh pair for a second unmatched shape: a non-numeric uid where the first had a lowercase state.
    ("uid-then-fresh", ("live", 3, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        &[Fresh])),
    // A valid zombie row on the retry is gone by the original Z check at its first observation: two ps children in all.
    ("lower-then-zombie", ("gone", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B",
        &[])),
    // The retry's ordinary liveness probe reports the process absent (ESRCH): gone on one ps child, with no extra probe.
    ("lower-then-absent", ("gone", 1, 2,
        "B,K,B2000,X:success:2000,B,B,B,K!ESRCH",
        &[])),
    // Two unmatched rows are the permitted retry and no more: the second attempt fails with the row's own shape, and no
    // signal is sent. Calls: att1 [K, ps]; att2 [K, ps]; then the failure.
    ("persistent-lower", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "unreadable-row"), Annotation("attempt", "2/2"), Annotation("observation", "first"), Annotation("row", "unmatched"), Group("current", ["2", "2000", "7", "success", "0", "none", "none"]), Group("last", ["2", "2000", "7", "success", "0", "none", "none"]), Probe("not-eligible")])),
    // A timed-out first attempt uses the one retry; the retry's unmatched row is a second failure and is not retried again.
    ("timeout-then-lower", ("threw", 2, 2,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "unreadable-row"), Annotation("attempt", "2/2")])),
    // An unmatched first row uses the one retry; the retry's timeout is the second failure and escapes unchanged, with its
    // own cause. Calls: att1 [K, ps unmatched]; att2 [K, ps timeout].
    ("lower-then-timeout", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:timeout:2000,B,B",
        &[Thrown("X2", "C2"), Annotation("kind", "timeout"), Annotation("signal", "SIGKILL"), Annotation("code", "ETIMEDOUT"), Annotation("attempt", "2/2"), Annotation("observation", "first"), Group("current", ["2", "2000", "2000", "timeout", "none", "SIGKILL", "ETIMEDOUT"])])),
    // A valid first observation, an unmatched second one, then a retry whose stamp differs: the retry is rejected as an
    // inconsistent identity and nothing from the unmatched row is trusted. Calls: att1 [K, ps, ps unmatched]; att2 [K, ps].
    ("good-then-lower-then-stamp", ("threw", 3, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "generic"), Annotation("attempt", "2/2"), Annotation("observation", "first")])),
    // As above, with the command changed on the retry rather than the stamp: the retry is rejected as inconsistent.
    ("good-then-lower-then-command", ("threw", 3, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "generic"), Annotation("attempt", "2/2")])),
    // As above, with only the environment changed on the retry: the retry is rejected as inconsistent.
    ("good-then-lower-then-env", ("threw", 3, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "generic"), Annotation("attempt", "2/2")])),
    // A valid first observation does not stand in for proof: after an unmatched second observation the retry takes two
    // fresh coherent observations, and the returned identity comes from that pair. Four ps children in all.
    ("good-then-lower-then-fresh", ("live", 4, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        &[Fresh])),
    // Empty ps output is not an unmatched row: no retry, one ps child, and the unchanged unreadable-row failure.
    ("empty", ("threw", 1, 1,
        "B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "unreadable-row"), Annotation("output", "empty"), Annotation("attempt", "1/2")])),
    // Whitespace-only ps output trims to empty: it is not eligible either, and the lookup makes one ps child.
    ("blank", ("threw", 1, 1,
        "B,K,B2000,X:success:2000,B,B,B",
        &[Annotation("kind", "unreadable-row"), Annotation("attempt", "1/2")])),
    // A ps child that exits nonzero is not retried, and its liveness check runs as before: the existing control.
    ("exit-once", ("threw", 1, 2,
        "B,K,B2000,X:exit1:2000,B,K,B",
        &[Thrown("X1", "C1"), Annotation("kind", "exit"), Annotation("status", "1"), Annotation("attempt", "1/2")])),
    // The catch's budget check runs before the retry decision. Exhausted there, it wins over the unmatched row, and the
    // retry never starts. Calls: att1 [K, ps unmatched, budget exhausted at the catch].
    ("lower-budget-at-catch", ("threw", 1, 1,
        "B,K,B2000,X:success:2000,B,B!E,B!E",
        &[Thrown("E", "none"), Annotation("kind", "deadline"), Annotation("attempt", "1/2"), Annotation("observation", "first")])),
    // Exhausted at the retry's liveness check, the budget error escapes instead of the unmatched row's error.
    ("lower-budget-before-retry", ("threw", 1, 1,
        "B,K,B2000,X:success:2000,B,B,B!E,B!E",
        &[Thrown("E", "none"), Annotation("kind", "deadline"), Annotation("attempt", "2/2"), Annotation("observation", "liveness")])),
    // An unknown liveness error (EPERM) on the retry is not absence: it escapes as the probe's own error, not as gone.
    ("lower-then-eperm", ("threw", 1, 2,
        "B,K,B2000,X:success:2000,B,B,B,K!EPERM,B",
        &[Thrown("P", "none"), Annotation("kind", "generic"), Annotation("code", "EPERM"), Annotation("observation", "liveness"), Annotation("attempt", "2/2")])),
    // An unknown liveness error on the first probe is not absence either: the probe's error escapes with no ps child run.
    ("eperm-first", ("threw", 0, 1,
        "B,K!EPERM,B",
        &[Thrown("P", "none"), Annotation("code", "EPERM"), Annotation("attempt", "1/2")])),
    // The control for every case above: two valid fresh rows and no unmatched row return the identity on the one attempt.
    ("valid-control", ("live", 2, 1,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        &[Fresh])),
    // Explicit post-signal context on the branded final row: a mocked probe throwing a captured native ESRCH returns gone.
    // Calls: att1 [K, ps row]; att2 [K, ps row]; the proof probe [budget, K!ESRCH, budget]. Returns gone with no signal.
    ("post-absent-esrch", ("gone", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!ESRCH,B",
        &[])),
    // A live probe after the branded final row is not absence: the original row Error escapes, with no new signal.
    ("post-probe-alive", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K,B,B",
        &[Original, Annotation("kind", "unreadable-row"), Annotation("attempt", "2/2"), Probe("alive")])),
    // EPERM from the proof probe is unknown, not absence: fail closed on the original row Error.
    ("post-probe-eperm", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!EPERM,B,B",
        &[Original, Probe("eperm")])),
    // EACCES from the proof probe is unknown, not absence: fail closed on the original row Error.
    ("post-probe-eacces", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!EACCES,B,B",
        &[Original, Probe("other")])),
    // An errno other than ESRCH from the proof probe fails closed on the original row Error.
    ("post-probe-unknown", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!UNKNOWN,B,B",
        &[Original, Probe("other")])),
    // An Error whose message reads ESRCH but carries no errno code is not native absence: fail closed.
    ("post-probe-message-only", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!MESSAGE,B,B",
        &[Original, Probe("other")])),
    // An Error carrying code ESRCH but no native syscall or errno is forged, not native absence: fail closed.
    ("post-probe-forged-esrch", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!FORGED,B,B",
        &[Original, Probe("esrch-non-native")])),
    // Guard test, green on the current predicate: an Error with code ESRCH and the native errno but syscall 'open' is not
    // native absence, so the lookup fails closed and reports esrch-non-native.
    ("post-probe-forged-esrch-wrong-syscall", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!WRONG-SYSCALL,B,B",
        &[Original, Probe("esrch-non-native")])),
    // Guard test, green on the current predicate: an Error with code ESRCH and syscall 'kill' but errno -1 (EPERM's) is
    // not native absence, so the lookup fails closed and reports esrch-non-native.
    ("post-probe-forged-esrch-wrong-errno", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!WRONG-ERRNO,B,B",
        &[Original, Probe("esrch-non-native")])),
    // Guard test, green on the current predicate: a plain object carrying all three native ESRCH fields is not an Error
    // instance, so the lookup fails closed; its code still classifies the outcome as esrch-non-native.
    ("post-probe-forged-esrch-not-error", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!NOT-ERROR,B,B",
        &[Original, Probe("esrch-non-native")])),
    // The deadline is exhausted before the proof probe: the probe is not made, and the budget error wins over the row.
    ("post-deadline-before-probe", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B!E,B!E",
        &[Thrown("E", "none"), Probe("not-reached-deadline")])),
    // The deadline is exhausted after an ESRCH probe: the budget error still escapes, and the probe's result is not accepted.
    ("post-deadline-after-probe", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!ESRCH,B!E,B!E",
        &[Thrown("E", "none"), Probe("esrch-native")])),
    // A timed-out first attempt and a final row share the retry budget; a captured native ESRCH on the mocked probe returns gone.
    ("post-mixed-timeout-then-row", ("gone", 2, 3,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:success:2000,B,B,B,K!ESRCH,B",
        &[])),
    // A row first and a timed-out final attempt: the final timeout is not eligible, so the timeout escapes with no probe.
    ("post-mixed-row-then-timeout", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:timeout:2000,B,B",
        &[Thrown("X2", "C2")])),
    // A final exit is excluded: the ordinary liveness check runs and the exit escapes with no extra probe.
    ("post-exit-final", ("threw", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:exit1:2000,B,K,B",
        &[Thrown("X2", "C2")])),
    // An empty final output is not a branded row: no proof probe, and the unchanged unreadable-row failure escapes.
    ("post-empty-final", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[])),
    // A row-shaped Error from the child that the module did not brand is not eligible: no proof probe, the error escapes.
    ("post-forged-error", ("threw", 1, 2,
        "B,K,B2000,X:forged:2000,B,K,B",
        &[Field("thrown", "F")])),
    // A changed identity on the final attempt is an inconsistency, not a branded row: no fallback probe runs.
    ("post-stamp-inconsistent", ("threw", 3, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Field("thrown_shape", "other")])),
    // A fresh coherent pair on the retry is live: the proof path is never reached, so its probe is not made.
    ("post-fresh-pair-no-probe", ("live", 4, 2,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        &[Fresh])),
    // Forwarding through the real process_identity, with its OS calls mocked: the post-signal option reaches the snapshot,
    // so the mocked probe's captured native ESRCH makes identity return gone for the branded final row.
    ("identity-post-absent", ("gone", 2, 3,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B,K!ESRCH,B",
        &[])),
    // Default guard: process_identity called without the option retains the row failure and makes no extra proof probe.
    ("identity-default", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Original])),
    // Without the explicit post-signal option the same branded final row gets no probe, the default contract.
    ("post-initial-pass-false", ("threw", 2, 2,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        &[Original, Probe("not-eligible")])),
];
