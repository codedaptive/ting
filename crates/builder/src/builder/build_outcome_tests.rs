// codechi:test rit
use super::build_outcome::build_outcome;
use ::index::{new_index_result, ResolutionOutcome};
use ::store::StoreError;
use ::watch_sync::WatchSyncError;

#[test]
fn a_build_that_is_not_a_success_is_a_failed_build_that_says_why() {
    let mut result = new_index_result(1, 0.0);
    result.success = true;
    assert_eq!(build_outcome(Ok(result.clone())), Ok(()));
    result.success = false;
    result.resolution = ResolutionOutcome::Failed { error: "disk I/O error".into() };
    assert_eq!(
        build_outcome(Ok(result.clone())),
        Err(WatchSyncError::Failed("the cold build failed: resolution stopped: disk I/O error".into()))
    );
    result.resolution = ResolutionOutcome::NotRun { reason: "cancelled".into() };
    assert_eq!(
        build_outcome(Ok(result)),
        Err(WatchSyncError::Failed("the cold build failed: it did not run to the end".into()))
    );
    assert_eq!(
        build_outcome(Err(::index::ProjectIndexError { error: StoreError::ReadOnly, warnings: vec![] }.into())),
        Err(WatchSyncError::Failed(
            "the cold build failed: the index was opened for reading; writes need the builder".into()
        ))
    );
}
