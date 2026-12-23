// codechi:test zut
use super::build_outcome::build_outcome;
use super::index_result_from_tests::through_worker;
use super::worker_built_from_tests::result;
use super::BuildAnswer;
use ::index::ResolutionOutcome;

#[test]
fn worker_preserves_reply_and_verdict() {
    for resolution in [
        ResolutionOutcome::Failed { error: "locked".into() },
        ResolutionOutcome::Ran(Default::default()),
        ResolutionOutcome::NotRun { reason: "cancelled".into() },
    ] {
        let before = result(resolution);
        let after = through_worker(&before);
        assert_eq!(after.resolution, before.resolution);
        assert_eq!(BuildAnswer::from(&after), BuildAnswer::from(&before));
        assert_eq!(build_outcome(Ok(after)), build_outcome(Ok(before)));
    }
}
