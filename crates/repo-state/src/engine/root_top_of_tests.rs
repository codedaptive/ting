// codechi:test zut
use super::{root_top_of, RootTop};
use crate::fake_vcs::FakeVcs;
use crate::{temp_dir, VcsError};

#[test]
fn distinguishes_held_unknown_and_roots_under_the_working_copy_top() {
    let top = temp_dir("root-top-of");
    std::fs::create_dir_all(top.join("a/b")).unwrap();
    let canonical_top = std::fs::canonicalize(&top).unwrap();
    for (case, root, answer, expected) in [
        ("no working copy", top.join("a"), Err(VcsError::NotAWorkingCopy), RootTop::Held),
        ("vcs unavailable", top.join("a"), Err(VcsError::Unavailable), RootTop::Unknown),
        (
            "root is the top",
            top.to_path_buf(),
            Ok(top.to_path_buf()),
            RootTop::Under { top: canonical_top.clone(), prefix: "".into() },
        ),
        (
            "root two folders down",
            top.join("a/b"),
            Ok(top.to_path_buf()),
            RootTop::Under { top: canonical_top, prefix: "a/b/".into() },
        ),
        ("root outside the answered top", top.join("a"), Ok(top.join("a/b")), RootTop::Held),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| answer.clone()),
            ..Default::default()
        };
        assert_eq!(root_top_of(&vcs, &root), expected, "{case}");
    }
}
