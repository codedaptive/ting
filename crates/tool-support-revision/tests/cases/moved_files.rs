use vcs_fake::Repository;
use ::ccvcslib::{ChangeKind, ChangedPath, ChangesSince, Revision};
use shared::Language;
use std::path::Path;
use tool_support_project::test_project::file_record;
use tool_support_revision::moved_files::moved_files;

fn changed(path: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: path.into(), kind }
}

#[test]
fn moved_files_lists_the_used_files_changed_since_the_recorded_revision() {
    let used = ["src/c.rs", "src/a.rs", "src/b.rs", "src/old.rs"].map(|path| file_record(path, Language::Rust, 1));
    let rows: [(&str, &str, Option<Vec<ChangedPath>>, Vec<&str>, usize); 6] = [
        (
            "changed and deleted, in the used order",
            "abc",
            Some(vec![changed("src/a.rs", ChangeKind::Changed), changed("src/c.rs", ChangeKind::Deleted)]),
            vec!["src/c.rs", "src/a.rs"],
            1,
        ),
        (
            "a rename lists its old path",
            "abc",
            Some(vec![changed("src/new.rs", ChangeKind::Renamed { from: "src/old.rs".into() })]),
            vec!["src/old.rs"],
            1,
        ),
        ("an added file not used", "abc", Some(vec![changed("src/z.rs", ChangeKind::Added)]), vec![], 1),
        ("nothing changed", "abc", Some(vec![]), vec![], 1),
        ("changes unreadable", "abc", None, vec![], 1),
        (
            "empty recorded revision: not asked",
            "",
            Some(vec![changed("src/a.rs", ChangeKind::Changed)]),
            vec![],
            0,
        ),
    ];
    for (name, recorded, changes, expected, asks) in rows {
        let vcs = Repository { changes: Some(Ok(changes.map(|paths| ccvcslib::Changes { paths, patch: None }))), ..Default::default() };
        assert_eq!(moved_files(&vcs, Path::new("/repo"), recorded, &used), expected, "{name}");
        let asked = vcs.asked.into_inner();
        assert_eq!(asked.len(), asks, "{name}");
        if asks == 1 {
            assert_eq!(asked[0], ChangesSince::Revision(Revision(recorded.into())), "{name}");
        }
    }
}
