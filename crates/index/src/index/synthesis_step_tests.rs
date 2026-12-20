// codechi:test rit
use super::synthesis_step::synthesis_step;
use super::{new_index_result, ResolutionOutcome};

#[test]
fn not_run_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::NotRun { reason: "disabled".into() };
    let before = result.clone();
    synthesis_step(
        &mut result,
        &mut |_| panic!("progress must not be reported"),
        || panic!("synthesis must not run"),
        || panic!("settle must not run"),
        || panic!("edge count must not run"),
    );
    assert_eq!(result, before);
}

#[test]
fn failed_resolution_skips_synthesis_without_changing_result() {
    let mut result = new_index_result(4, 1.0);
    result.resolution = ResolutionOutcome::Failed { error: "resolution failed".into() };
    let before = result.clone();
    synthesis_step(
        &mut result,
        &mut |_| panic!("progress must not be reported"),
        || panic!("synthesis must not run"),
        || panic!("settle must not run"),
        || panic!("edge count must not run"),
    );
    assert_eq!(result, before);
}
