// codechi:test rit
//! Tests of `IndexOptions`. The clone case is a unit test: it builds the options by hand. The default case is an
//! integration test, in `mod integration`: `IndexOptions::default()` reads CCTING_NO_PARALLEL_RESOLVE and
//! CCTING_RESOLVE_WORKERS from the environment.

use super::IndexOptions;
use ::source_files::ScanConfig;
use ::repo_state::git::fake_vcs::FakeVcs;

#[test]
fn zut_cloning_for_a_scan_snapshot_keeps_every_non_scan_option_and_git_identity() {
    let git = FakeVcs::default();
    let options = IndexOptions {
        scan: None,
        threads: 2,
        window: 3,
        files_per_batch: 4,
        indexed_at: Some(77),
        resolve: false,
        resolve_batch: 5,
        git: Some(&git),
        parallel_resolve: false,
        resolve_workers: Some(3),
        job_step: true,
        step_begin: None,
        scope_digest: Some("digest".into()),
        time_left: None,
        cold_reservations: None,
        identity: None,
        required_chain: None,
    };
    let snapshot = IndexOptions {
        scan: Some(ScanConfig {
            exclude: vec!["generated/".into()],
            ..ScanConfig::default()
        }),
        ..options.clone()
    };
    assert_eq!(snapshot.threads, 2);
    assert_eq!(snapshot.window, 3);
    assert_eq!(snapshot.files_per_batch, 4);
    assert_eq!(snapshot.indexed_at, Some(77));
    assert!(!snapshot.resolve);
    assert_eq!(snapshot.resolve_batch, 5);
    assert!(!snapshot.parallel_resolve);
    assert_eq!(snapshot.resolve_workers, Some(3));
    assert!(snapshot.job_step);
    assert_eq!(snapshot.scope_digest.as_deref(), Some("digest"));
    assert!(std::ptr::addr_eq(snapshot.git.unwrap(), options.git.unwrap()));
    assert!(options.scan.is_none(), "materializing a snapshot does not replace caller intent");
    let mut cloned = snapshot.clone();
    cloned.scan.as_mut().unwrap().exclude.clear();
    assert_eq!(snapshot.scan.as_ref().unwrap().exclude, ["generated/"]);
}

mod integration {
    use super::super::IndexOptions;

    #[test]
    fn zit_the_default_leaves_scan_policy_to_the_entry_point_with_resolution() {
        let options = IndexOptions::default();
        assert_eq!(options.scan, None);
        assert_eq!(
            (
                options.threads,
                options.window,
                options.files_per_batch,
                options.resolve_batch
            ),
            (0, 0, 0, 0)
        );
        assert_eq!(options.indexed_at, None);
        assert!(options.resolve && options.git.is_none() && !options.job_step && options.scope_digest.is_none());
    }
}
