// codechi:test zut

use super::IndexOptions;
use ::source_files::ScanConfig;
use ::repo_state::git::fake_vcs::FakeVcs;

#[test]
fn zut_cloning_for_a_scan_snapshot_keeps_every_non_scan_option_and_git_identity() {
    let git = FakeVcs::default();
    let files = ::source_files::DiskFileSource;
    let options = IndexOptions {
        files: Some(&files),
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
        commit_tree: true,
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
    assert!(snapshot.commit_tree);
    assert_eq!(snapshot.scope_digest.as_deref(), Some("digest"));
    assert!(std::ptr::addr_eq(snapshot.files.unwrap(), options.files.unwrap()));
    assert!(std::ptr::addr_eq(snapshot.git.unwrap(), options.git.unwrap()));
    assert!(options.scan.is_none(), "materializing a snapshot does not replace caller intent");
    let mut cloned = snapshot.clone();
    cloned.scan.as_mut().unwrap().exclude.clear();
    assert_eq!(snapshot.scan.as_ref().unwrap().exclude, ["generated/"]);
}
