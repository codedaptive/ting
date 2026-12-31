// codechi:test zut
use super::root_prefix;
use crate::fake_vcs::FakeVcs;
use crate::{temp_dir, VcsError};

#[test]
fn names_the_top_and_the_roots_path_below_it() {
    let top = temp_dir("root-prefix");
    std::fs::create_dir_all(top.join("a/b")).unwrap();
    let canonical_top = std::fs::canonicalize(&top).unwrap();
    for (case, root, answers, expected) in [
        ("root is the top", top.to_path_buf(), true, Some((canonical_top.clone(), String::new()))),
        ("root two folders down", top.join("a/b"), true, Some((canonical_top.clone(), "a/b/".to_string()))),
        ("no working copy", top.join("a"), false, None),
    ] {
        let answer_top = top.to_path_buf();
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| if answers { Ok(answer_top.clone()) } else { Err(VcsError::Unavailable) }),
            ..Default::default()
        };
        assert_eq!(root_prefix(&vcs, &root), expected, "{case}");
    }
}
