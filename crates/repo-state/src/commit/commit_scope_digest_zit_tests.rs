// codechi:test zit
use std::path::Path;

use super::commit_scope_digest::commit_scope_digest;
use super::revision_vcs::RevisionVcs;
use crate::Revision;

mod integration {
    use super::*;
    use crate::git::temp_dir;

    #[test]
    fn commit_scope_digest_moves_with_the_exclude_file_of_a_common_dir() {
        #[rustfmt::skip]
        let rows: [(&str, bool, &[u8], &[u8], bool); 3] = [
            ("a common dir whose exclude file is unchanged", true, b"gen/\n", b"gen/\n", true),
            ("a common dir whose exclude file changed", true, b"gen/\n", b"out/\n", false),
            ("a folder that is not a common dir: its info/exclude is not read", false, b"gen/\n", b"out/\n", true),
        ];
        for (i, (row, common, before, after, equal)) in rows.into_iter().enumerate() {
            let dir = temp_dir(&format!("commit-scope-common-{i}"));
            if common {
                std::fs::write(dir.join("HEAD"), b"ref: refs/heads/main\n").unwrap();
                std::fs::create_dir_all(dir.join("objects")).unwrap();
            }
            std::fs::create_dir_all(dir.join("info")).unwrap();
            let vcs = RevisionVcs { ignore_rule_files: Box::new(|_: &Path| Ok(vec![])), ..RevisionVcs::default() };
            std::fs::write(dir.join("info").join("exclude"), before).unwrap();
            let digest_before = commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
            std::fs::write(dir.join("info").join("exclude"), after).unwrap();
            assert_eq!(commit_scope_digest(&vcs, &dir, &Revision("c1".into())) == digest_before, equal, "{row}");
        }
    }

    #[test]
    fn commit_scope_digest_of_a_common_dir_differs_from_one_without_its_exclude_file() {
        let dir = temp_dir("commit-scope-common-absent");
        std::fs::write(dir.join("HEAD"), b"ref: refs/heads/main\n").unwrap();
        std::fs::create_dir_all(dir.join("objects")).unwrap();
        let vcs = RevisionVcs { ignore_rule_files: Box::new(|_: &Path| Ok(vec![])), ..RevisionVcs::default() };
        let absent = commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
        std::fs::create_dir_all(dir.join("info")).unwrap();
        std::fs::write(dir.join("info").join("exclude"), b"gen/\n").unwrap();
        assert_ne!(commit_scope_digest(&vcs, &dir, &Revision("c1".into())), absent);
    }
}
