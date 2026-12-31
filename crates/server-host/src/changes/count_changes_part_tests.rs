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
    let rows: [(&str, Option<&dyn FreshSync>, Option<&'static str>, Option<&str>, bool, bool, Option<Option<Vec<String>>>, PendingChangeCounts, bool); 11] = [
        ("pending", Some(&pending), Some("abc123"), Some("abc123"), true, false, Some(Some(vec!["src/a.rs".into()])), counted, true),
        ("pending, moved", Some(&pending), Some("def456"), Some("abc123"), true, true, Some(None), counted, false),
        ("no record", Some(&absent), Some("abc123"), Some("abc123"), true, true, Some(None), counted, false),
        ("quiet", Some(&quiet), Some("abc123"), Some("abc123"), true, true, None, PendingChangeCounts::default(), false),
        ("quiet, sparse unread", Some(&quiet), Some("abc123"), Some("abc123"), true, false, None, PendingChangeCounts::default(), true),
        ("quiet, moved", Some(&quiet), Some("def456"), Some("abc123"), true, true, Some(None), counted, false),
        ("quiet, head unreadable", Some(&quiet), None, Some("abc123"), true, true, Some(None), counted, false),
        ("quiet, no recorded commit", Some(&quiet), Some("abc123"), None, true, true, Some(None), counted, false),
        ("no sync", None, Some("abc123"), Some("abc123"), true, true, Some(None), counted, false),
        ("pending, unsettled", Some(&pending), Some("abc123"), Some("abc123"), false, true, Some(None), counted, false),
        ("quiet, unsettled", Some(&quiet), Some("abc123"), Some("abc123"), false, true, Some(None), counted, false),
    ];
    for (case, sync, head, recorded, settled, readable, expected_call, expected_counts, expected_unread) in rows {
        let vcs = FakeVcs {
            revision: Box::new(move |_| head.map(|h| Revision(h.into())).ok_or(VcsError::Unavailable)),
            ..FakeVcs::default()
        };
        let mut call = None;
        let report = count_changes_part(
            sync,
            Path::new("/index"),
            &vcs,
            Path::new("/repo"),
            recorded,
            || {
                assert!(head.is_some() && head == recorded, "{case}: checked scope off the recorded commit");
                Ok(settled)
            },
            || {
                assert!(expected_call.is_none(), "{case}: probed sparse set before counting");
                readable
            },
            |watched| {
                call = Some(watched.map(<[String]>::to_vec));
                Ok(PendingChangeReport { counts: counted, sparse_unread: !readable })
            },
        ).unwrap();
        assert_eq!(call, expected_call, "{case}");
        assert_eq!(report.counts, expected_counts, "{case}");
        assert_eq!(report.sparse_unread, expected_unread, "{case}");
    }
}
