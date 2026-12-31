// codechi:test rit
use super::super::builder_test_support::{idle_shared, repo};
use super::super::cold_build_job::job_with;
use ::index::{build_project_index, new_index_result, IndexOptions, IndexPhase};

#[test]
fn a_held_build_keeps_its_reservation_through_the_disk_write() {
    let root = repo("cold-disk-flush");
    let (shared, _) = idle_shared("cold-disk-flush");
    let mut held_at_write = false;
    let built = job_with(&shared, "job-1", &root.to_string_lossy(), |_| None, |_| {}, |path, db, options, timeout, _, cancel| {
        let options = IndexOptions { resolve: false, ..options.clone() };
        let result = build_project_index(path, db, &options, timeout, &mut |progress| {
            if progress.phase == IndexPhase::Storing && progress.current > 0 {
                held_at_write = shared.cold_reservations.total() > 0;
            }
        }, cancel);
        assert_eq!(shared.cold_reservations.total(), 0);
        Ok(result?)
    });
    assert_eq!(built, Ok(()));
    assert!(held_at_write);
}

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
