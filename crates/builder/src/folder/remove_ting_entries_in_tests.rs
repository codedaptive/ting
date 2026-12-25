// codechi:test zut
use std::io::ErrorKind;
use std::path::Path;

use store::location::{KeptEntry, KeptReason, RemovalFailure, RemovalReport};

use super::remove_ting_entries_in::ting_removal_of;
use super::TingRemoval;

#[test]
fn ting_removal_names_what_the_report_kept_unlinked_and_failed() {
    let dir = Path::new("/p/.ccting");
    let kept = |path, reason| KeptEntry { path, reason };
    let rows = [
        (
            "kept",
            RemovalReport {
                kept: vec![
                    kept(dir.join("writer.pid"), KeptReason::Lock),
                    kept(dir.join("rebuild").join("stray.txt"), KeptReason::Foreign),
                    kept(dir.join("keep.txt"), KeptReason::Foreign),
                    kept(dir.join(".gitignore"), KeptReason::EditedGitignore),
                ],
                ..Default::default()
            },
            TingRemoval {
                kept: vec![
                    (".gitignore".into(), KeptReason::EditedGitignore),
                    ("keep.txt".into(), KeptReason::Foreign),
                    ("rebuild/stray.txt".into(), KeptReason::Foreign),
                ],
                unlinked: vec![],
            },
        ),
        (
            "folder itself kept",
            RemovalReport { kept: vec![kept(dir.to_path_buf(), KeptReason::Foreign)], ..Default::default() },
            TingRemoval { kept: vec![(".ccting".into(), KeptReason::Foreign)], unlinked: vec![] },
        ),
        (
            "unlinked",
            RemovalReport { unlinked: vec![dir.join("ccting.db"), dir.join("ccting-search.db")], ..Default::default() },
            TingRemoval { kept: vec![], unlinked: vec!["ccting-search.db".into(), "ccting.db".into()] },
        ),
    ];
    for (name, report, expected) in rows {
        assert_eq!(ting_removal_of(dir, report).unwrap(), expected, "{name}");
    }

    let failed = RemovalReport {
        not_removed: vec![dir.join("ccting.db"), dir.join("db.key")],
        failure: Some(RemovalFailure {
            path: dir.join("ccting-search.db"),
            kind: ErrorKind::PermissionDenied,
            message: "denied".into(),
        }),
        ..Default::default()
    };
    let error = ting_removal_of(dir, failed).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    for name in ["denied", "ccting-search.db", "ccting.db", "db.key"] {
        assert!(error.to_string().contains(name), "{name}: {error}");
    }
}
