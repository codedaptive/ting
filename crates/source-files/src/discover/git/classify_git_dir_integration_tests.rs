// codechi:test zit
use crate::discover::{classify_git_dir, GitDirKind};

mod integration {
    use std::fs;

    use super::*;
    use ccvcslib::GitVcs;

    #[test]
    fn classify_git_dir_follows_the_vcs_answer_on_disk() {
        let root = std::env::temp_dir().join(format!("tessera-classify-vcs-{}", std::process::id()));
        for dir in ["clone/.git", "plain", "wt"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("wt/.git"), "gitdir:\n/r/.git/worktrees/wt\n").unwrap();

        let vcs = GitVcs::default();
        let clone = classify_git_dir(&vcs, &root.join("clone"));
        let plain = classify_git_dir(&vcs, &root.join("plain"));
        let worktree = classify_git_dir(&vcs, &root.join("wt"));
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(clone, GitDirKind::Embedded);
        assert_eq!(plain, GitDirKind::None);
        assert_eq!(worktree, GitDirKind::Worktree);
    }
}
