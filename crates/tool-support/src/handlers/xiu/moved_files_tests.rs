// codechi:test zit
use super::moved_files::moved_files;
use super::revision_moved_tests::FakeVcs;
use crate::project::test_project::{file_record, TestProject};
use ::ccvcslib::{ChangeKind, ChangedPath, ChangesSince, Revision, Vcs, VcsError};
use crate::folder::sparse_head_test_support::SparseHead;
use ::shared::git::default_vcs;
use ::shared::Language;
use std::cell::RefCell;
use std::path::Path;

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
        ("empty recorded revision: not asked", "", Some(vec![changed("src/a.rs", ChangeKind::Changed)]), vec![], 0),
    ];
    for (name, recorded, changes, expected, asks) in rows {
        let vcs = FakeVcs { head: None, changed: changes, asked: RefCell::new(Vec::new()) };
        assert_eq!(moved_files(&vcs, Path::new("/repo"), recorded, &used), expected, "{name}");
        let asked = vcs.asked.into_inner();
        assert_eq!(asked.len(), asks, "{name}");
        if asks == 1 {
            assert_eq!(asked[0], ChangesSince::Revision(Revision(recorded.into())), "{name}");
        }
    }
}

#[test]
fn moved_files_omits_unknown_sparse_membership() {
    let root = Path::new("/repo");
    for (name, error, path) in [
        ("unavailable root", Some(VcsError::Unavailable), "src/a.rs"),
        ("faulty sparse query", None, "faulty/a.rs"),
    ] {
        let vcs = SparseHead {
            root: root.to_path_buf(),
            error,
            changed: Some(vec![changed(path, ChangeKind::Changed)]),
            ..Default::default()
        };
        let used = [file_record(path, Language::Rust, 1)];
        assert_eq!(moved_files(&vcs, root, "abc", &used), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn moved_files_omits_paths_left_out_by_sparse_checkout() {
    let fixture = TestProject::with_rows("moved-files-left-out", &[], &[], &[], false);
    fixture.sparse_checkout(&[("inside/a.rs", "fn a() {}\n"), ("outside/b.rs", "fn b() {}\n")], "inside");
    let root = fixture.root();
    let recorded = default_vcs().revision(root).unwrap().0.trim().to_owned();
    fixture.git(&["sparse-checkout", "disable"]);
    std::fs::write(root.join("inside/a.rs"), "fn a_changed() {}\n").unwrap();
    std::fs::write(root.join("outside/b.rs"), "fn b_changed() {}\n").unwrap();
    fixture.git(&["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qam", "moved"]);
    fixture.git(&["sparse-checkout", "set", "inside"]);
    let used = ["inside/a.rs", "outside/b.rs"].map(|path| file_record(path, Language::Rust, 1));
    let rows = [
        ("held path HEAD moved is listed", "inside/a.rs", true),
        ("left-out path HEAD moved is omitted", "outside/b.rs", false),
    ];
    for (name, path, expected) in rows {
        assert_eq!(moved_files(&default_vcs(), root, &recorded, &used).iter().any(|moved| moved == path), expected, "{name}");
    }
}
