// codechi:test rit
//! `run_cold_build` hands the shared build the program's version control, driven through `job_with`
//! (cold_build_job.rs) over a real repository and rebuild lock.

use super::super::builder_test_support::{idle_shared, repo};
use super::super::cold_build_job::job_with;
use ::index::new_index_result;

#[test]
fn a_cold_build_gives_the_shared_build_version_control_so_it_records_head() {
    let root = repo("run-cold-build-git");
    let (shared, _) = idle_shared("run-cold-build-git");
    let key = root.to_string_lossy().into_owned();
    let mut git_given = None;
    let built = job_with(&shared, "job-1", &key, |_| None, |_| {}, |_, _, options, _, _, _| {
        git_given = Some(options.git.is_some());
        let mut result = new_index_result(0, 0.0);
        result.success = true;
        Ok(result)
    });
    assert_eq!(built, Ok(()));
    assert_eq!(git_given, Some(true), "the shared build must get a Vcs to record indexed_at_commit");
}
