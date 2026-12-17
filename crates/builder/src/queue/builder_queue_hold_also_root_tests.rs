// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, Runner};

#[test]
fn hold_also_root_fences_only_the_running_jobs_folder() {
    for (case, folder, expected) in [
        ("waiting", None, true),
        ("running", None, false),
        ("unknown", None, false),
        ("other-folder", Some(".other"), true),
    ] {
        let (dir, _, mut queue) = open_queue(case);
        let source = ::shared::git::canonical_path(&dir).to_string_lossy().into_owned();
        let id = queue.enqueue(JobKind::ColdBuild, "/target", None, &[]).unwrap();
        assert_eq!(queue.lease(Runner::Main).unwrap().id, id);
        queue.enqueue(JobKind::Sync, &source, folder, &[]).unwrap();
        if matches!(case, "running" | "other-folder") {
            queue.lease(Runner::Second).unwrap();
        }
        let owner = if case == "unknown" { "unknown" } else { &id };
        assert_eq!(queue.hold_also_root(owner, &dir.join(".").to_string_lossy()), expected, "{case}");
        if expected {
            assert!(queue.hold_also_root(owner, &source), "{case}");
            assert_eq!(queue.running[0].also_roots, [source], "{case}");
        } else {
            assert!(queue.running[0].also_roots.is_empty(), "{case}");
        }
        if matches!(case, "waiting" | "unknown") {
            assert_eq!(queue.lease(Runner::Second).is_none(), case == "waiting", "{case}");
        }
    }
}
