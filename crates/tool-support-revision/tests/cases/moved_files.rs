use vcs_fake::Repository;
use ::ccvcslib::{ChangesSince, Vcs, VcsError};
use shared::Language;
use std::path::Path;
use tool_support_project::test_project::file_record;
use tool_support_revision::moved_files::moved_files;

use vcs_steps::Step;

#[test]
fn moved_files_lists_the_used_files_changed_since_the_recorded_revision() {
    let root = Path::new("/repo");
    let used = ["src/c.rs", "src/a.rs", "src/b.rs", "src/old.rs"].map(|path| file_record(path, Language::Rust, 1));
    let rows: &[(&str, &[Step<'_, VcsError>], &[&str])] = &[
        ("used order", &[Step::Write("src/a.rs", "edited"), Step::Remove("src/c.rs")], &["src/c.rs", "src/a.rs"]),
        ("rename", &[Step::Remove("src/old.rs"), Step::Write("src/new.rs", "move")], &["src/old.rs"]),
        ("unused addition", &[Step::Write("src/z.rs", "new")], &[]),
        ("nothing changed", &[], &[]),
        ("unreadable", &[Step::Fail("changes", VcsError::Unavailable)], &[]),
    ];
    for &(name, steps, expected) in rows {
        let vcs = Repository::default();
        vcs.make_repository(root).unwrap();
        for (path, body) in [("src/a.rs", "a"), ("src/c.rs", "c"), ("src/old.rs", "move")] {
            vcs.apply(root, Step::Write(path, body)).unwrap();
        }
        vcs.stage_all(root).unwrap();
        let base = vcs.commit_index(root, "a", "a@b", "base").unwrap();
        for step in steps { vcs.apply(root, step.clone()).unwrap(); }
        vcs.stage_all(root).unwrap();
        assert!(moved_files(&vcs, root, "", &used).is_empty());
        assert!(vcs.asked.borrow().is_empty());
        assert_eq!(moved_files(&vcs, root, &base.0, &used), expected, "{name}");
        assert_eq!(vcs.asked.into_inner(), [ChangesSince::Revision(base)], "{name}");
    }
}
