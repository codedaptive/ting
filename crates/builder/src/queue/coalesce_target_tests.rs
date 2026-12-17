// codechi:test zit
use super::coalesce_target::coalesce_target;
use super::queue_test_support::job;
use super::{JobKind, QueuedJob, MAINTENANCE_ROOT};

#[test]
fn a_sync_joins_the_waiting_sync_of_its_root_and_folder_only() {
    let alt = QueuedJob { folder: Some("cg-alt".into()), ..job("alt", JobKind::Sync, "/d") };
    let waiting = [job("a", JobKind::Sync, "/a"), job("b", JobKind::CatchUp, "/b"), alt];
    let rows = [
        ("/a", None, Some("a"), "same root, default folder"),
        ("/b", None, None, "a catch-up is not a sync"),
        ("/c", None, None, "another root"),
        ("/a", Some("cg-alt"), None, "same root, another folder"),
        ("/d", None, None, "the default folder is not the named one"),
        ("/d", Some("cg-alt"), Some("alt"), "same root, same named folder"),
    ];
    for (root, folder, expected, case) in rows {
        let joined = coalesce_target(&waiting, JobKind::Sync, root, folder).map(|j| j.id.as_str());
        assert_eq!(joined, expected, "{case}");
    }
}

#[test]
fn other_kinds_never_coalesce() {
    let waiting = [job("w", JobKind::WatchSync, "/a"), job("c", JobKind::CatchUp, "/a"), job("s", JobKind::Sync, "/a")];
    for kind in [JobKind::WatchSync, JobKind::CatchUp, JobKind::ColdBuild, JobKind::Seed, JobKind::Open, JobKind::Recover] {
        assert!(coalesce_target(&waiting, kind, "/a", None).is_none(), "{kind:?}");
    }
}

#[test]
fn a_maintenance_job_never_coalesces_even_with_its_own_kind_on_its_root() {
    let kinds = [
        JobKind::MaintainCleanUp,
        JobKind::MaintainTruncateWal,
        JobKind::MaintainRemoveGone,
        JobKind::MaintainPins,
    ];
    let waiting: Vec<_> = kinds.iter().map(|&kind| job("m", kind, MAINTENANCE_ROOT)).collect();
    for kind in kinds {
        assert!(coalesce_target(&waiting, kind, MAINTENANCE_ROOT, None).is_none(), "{kind:?}");
    }
}
