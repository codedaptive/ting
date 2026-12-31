// codechi:test zit
use std::fs;
use std::path::Path;

use super::root_has_fewer_files_than;
use crate::git::fake_vcs::FakeVcs;
use crate::git::{temp_dir, WorkingCopyFiles};

#[test]
fn only_tracked_files_decide_when_vcs_answers() {
    let root = Path::new("repo");
    for (tracked, untracked, expected) in [
        (vec!["a", "b"], vec![], true),
        (vec!["a", "b", "c"], vec![], false),
        (vec!["a", "b"], vec!["c", "d"], true),
    ] {
        let vcs = FakeVcs {
            files: Box::new(move |_| {
                Ok(WorkingCopyFiles {
                    tracked: tracked.iter().copied().map(Into::into).collect(),
                    nested: vec![],
                    untracked: untracked.iter().copied().map(Into::into).collect(),
                })
            }),
            ..FakeVcs::default()
        };
        assert_eq!(root_has_fewer_files_than(&vcs, root, 3), expected);
        assert_eq!(*vcs.calls.borrow(), vec![("files", root.to_path_buf())]);
    }
}

#[test]
fn walk_counts_only_in_scope_regular_files_when_vcs_cannot_answer() {
    for (paths, bound, expected) in [
        (vec!["a", "src/b"], 3, true),
        (vec!["a", "src/b", "src/deep/c"], 3, false),
        (vec!["node_modules/pkg/a"], 1, true),
        (vec![".git/config", ".ccting/index"], 1, true),
        (vec![".gitignore", "src/generated/a", "src/generated/b"], 2, true),
    ] {
        let root = temp_dir("bounded-count");
        for path in &paths {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "src/generated/\n").unwrap();
        }
        assert_eq!(root_has_fewer_files_than(&FakeVcs::default(), &root, bound), expected, "{paths:?}");
    }
}
