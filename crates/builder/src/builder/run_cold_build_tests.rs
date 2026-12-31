// codechi:test zit
use ::index::new_index_result;
use ::repo_state::git::temp_dir;

use super::builder_test_support::idle_shared;
use super::run_cold_build::run_cold_build;

const JOB: &str = "job-1";

#[test]
fn a_cold_build_keeps_its_result_for_a_waiter_whether_explicit_or_plain() {
    for (row, explicit, waiter, kept) in [
        ("plain-waited", false, true, Some(3)),
        ("explicit-waited", true, true, Some(3)),
        ("plain-unwaited", false, false, None),
    ] {
        let (shared, _) = idle_shared(&format!("run-cold-build-{row}"));
        let root = temp_dir(&format!("run-cold-build-{row}-root"));
        if waiter {
            shared.lock().waiters.insert(JOB.into(), 1);
        }
        let built = run_cold_build(&shared, JOB, explicit, &root, None, || {}, |_, _, _, _, _, _| {
            let mut result = new_index_result(0, 0.0);
            result.success = true;
            result.files_indexed = 3;
            Ok(result)
        });
        assert_eq!(built, Ok(None), "{row}");
        assert_eq!(shared.lock().builds.get(JOB).map(|result| result.files_indexed), kept, "{row}");
    }
}
