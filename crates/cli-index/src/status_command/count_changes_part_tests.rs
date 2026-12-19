// codechi:test zut
use super::count_changes_part::count_changes_part;
use ::repo_state::fake_vcs::FakeVcs;
use ::repo_state::{PendingChangeCounts, Revision, VcsError};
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
                Ok(counted)
            },
        ).unwrap();
        assert_eq!(call, expected_call, "{case}");
        assert_eq!(counts, expected_counts, "{case}");
    }
}
