// codechi:test zut
use super::count_changes_part::count_changes_part;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{PendingChangeCounts, PendingChangeReport, Revision, VcsError};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use std::path::Path;

struct Watch {
    quiet: bool,
    paths: Option<Vec<String>>,
}

impl FreshSync for Watch {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn nothing_pending(&self, _: &Path) -> bool {
        self.quiet
    }

    fn pending_files(&self, _: &Path) -> Option<Vec<String>> {
        self.paths.clone()
    }
}

#[test]
fn count_changes_part_uses_the_watch_only_at_the_recorded_commit() {
    let pending = Watch { quiet: false, paths: Some(vec!["src/a.rs".into()]) };
    let absent = Watch { quiet: false, paths: None };
    let quiet = Watch { quiet: true, paths: Some(vec![]) };
    let counted = PendingChangeCounts { modified: 7, ..Default::default() };
    let rows: [(&str, Option<&dyn FreshSync>, Option<&'static str>, Option<&str>, bool, Option<Option<Vec<String>>>, PendingChangeCounts); 10] = [
        ("pending", Some(&pending), Some("abc123"), Some("abc123"), true, Some(Some(vec!["src/a.rs".into()])), counted),
        ("pending, moved", Some(&pending), Some("def456"), Some("abc123"), true, Some(None), counted),
        ("no record", Some(&absent), Some("abc123"), Some("abc123"), true, Some(None), counted),
        ("quiet", Some(&quiet), Some("abc123"), Some("abc123"), true, None, PendingChangeCounts::default()),
        ("quiet, moved", Some(&quiet), Some("def456"), Some("abc123"), true, Some(None), counted),
        ("quiet, head unreadable", Some(&quiet), None, Some("abc123"), true, Some(None), counted),
        ("quiet, no recorded commit", Some(&quiet), Some("abc123"), None, true, Some(None), counted),
        ("no sync", None, Some("abc123"), Some("abc123"), true, Some(None), counted),
        ("pending, unsettled", Some(&pending), Some("abc123"), Some("abc123"), false, Some(None), counted),
        ("quiet, unsettled", Some(&quiet), Some("abc123"), Some("abc123"), false, Some(None), counted),
    ];
    for (case, sync, head, recorded, settled, expected_call, expected_counts) in rows {
        let vcs = FakeVcs {
            revision: Box::new(move |_| head.map(|h| Revision(h.into())).ok_or(VcsError::Unavailable)),
            ..FakeVcs::default()
        };
        let mut call = None;
        let counts = count_changes_part(
            sync,
            Path::new("/index"),
            &vcs,
            Path::new("/repo"),
            recorded,
            || {
                assert!(head.is_some() && head == recorded, "{case}: checked scope off the recorded commit");
                Ok(settled)
            },
            |watched| {
                call = Some(watched.map(<[String]>::to_vec));
                Ok(PendingChangeReport { counts: counted, sparse_unread: false })
            },
        ).unwrap();
        assert_eq!(call, expected_call, "{case}");
        assert_eq!(counts, Some(expected_counts), "{case}");
    }
}

#[test]
fn count_changes_part_names_a_sparse_unread_count_unread() {
    for (case, report, expected) in [
        (
            "sparse unread",
            PendingChangeReport {
                counts: PendingChangeCounts { added: 2, modified: 3, removed: 4 },
                sparse_unread: true,
            },
            None,
        ),
        (
            "whole count",
            PendingChangeReport {
                counts: PendingChangeCounts { added: 2, modified: 3, removed: 4 },
                sparse_unread: false,
            },
            Some(PendingChangeCounts { added: 2, modified: 3, removed: 4 }),
        ),
    ] {
        let counts = count_changes_part(
            None,
            Path::new("/index"),
            &FakeVcs::default(),
            Path::new("/repo"),
            None,
            || Ok(true),
            |_| Ok(report),
        ).unwrap();
        assert_eq!(counts, expected, "{case}");
    }
}

mod integration {
    use super::{count_changes_part, PendingChangeCounts, PendingChangeReport, Watch};
    use ::index::{index_repo, IndexOptions, NoSearchSink};
    use ::repo_state::{index_settled, SCOPE_DIGEST_KEY};
    use ::shared::git::default_vcs;
    use ::shared::test_repo::{init_repo, TempDir};
    use ::source_files::ScanConfig;
    use ::store::location::database_path;
    use ::store::schema::INDEXED_AT_COMMIT_KEY;
    use ::store::Store;

    #[test]
    fn quiet_watch_skips_only_for_a_settled_git_index() {
        let dir = TempDir::new("status-quiet-watch");
        let root = init_repo(&dir.path);
        let store = Store::open_writer(&database_path(&root)).unwrap();
        let vcs = default_vcs();
        let scan = ScanConfig::default();
        let options = IndexOptions {
            threads: 1,
            git: Some(&vcs),
            scan: Some(scan.clone()),
            ..Default::default()
        };
        assert!(index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None)
            .unwrap()
            .success);
        let recorded = store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
        let quiet = Watch { quiet: true, paths: Some(vec![]) };
        let counted = PendingChangeCounts { modified: 1, ..Default::default() };
        let run = || {
            let mut call = None;
            let counts = count_changes_part(
                Some(&quiet),
                &root,
                &vcs,
                &root,
                Some(&recorded),
                || index_settled(&store, &vcs, &root, &scan),
                |watched| {
                    call = Some(watched.map(<[String]>::to_vec));
                    Ok(PendingChangeReport { counts: counted, sparse_unread: false })
                },
            )
            .unwrap();
            (call, counts)
        };

        assert_eq!(run(), (None, Some(PendingChangeCounts::default())), "settled");
        store.begin_index_job(1).unwrap();
        assert_eq!(run(), (Some(None), Some(counted)), "incomplete");
        store.finish_index_job(&Default::default(), &[], 2).unwrap();
        store.set_metadata(SCOPE_DIGEST_KEY, "changed", 3).unwrap();
        assert_eq!(run(), (Some(None), Some(counted)), "changed scope");
    }
}
