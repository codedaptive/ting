// codechi:test zut
use super::FaultReason;

#[test]
fn fault_reason_words() {
    for (reason, word) in [
        (FaultReason::JobDeadline, "job-deadline"),
        (FaultReason::StatusDeadline, "status-deadline"),
        (FaultReason::NotReady, "not-ready"),
        (FaultReason::Unreachable, "unreachable"),
        (FaultReason::Wedged, "wedged"),
        (FaultReason::DeadProcess, "dead-process"),
    ] {
        assert_eq!(reason.word(), word, "{reason:?}");
    }
}
