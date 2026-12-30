// codechi:test zit
use std::path::Path;

use ::vcs::{RevisionEntryKind, TreeEntry};

use super::commit_scope_digest::commit_scope_digest;
use super::revision_vcs::RevisionVcs;
use crate::{Revision, VcsError};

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
            let vcs = RevisionVcs {
                file_bytes_at_revision: Box::new(|_, _| Ok(None)),
                tree_entry: Box::new(|_, _| Ok(None)),
                ignore_rule_files: Box::new(|_: &Path| Ok(vec![])),
                ..RevisionVcs::default()
            };
            std::fs::write(dir.join("info").join("exclude"), before).unwrap();
            let digest_before = commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
            std::fs::write(dir.join("info").join("exclude"), after).unwrap();
            assert_eq!(commit_scope_digest(&vcs, &dir, &Revision("c1".into())) == digest_before, equal, "{row}");
        }
    }

    #[test]
    fn try_commit_scope_digest_reports_a_real_rule_read_failure() {
        let dir = temp_dir("commit-scope-rule-read-failure");
        let rule = dir.join("rule-directory");
        std::fs::create_dir_all(&rule).unwrap();
        assert_ne!(std::fs::read(&rule).unwrap_err().kind(), std::io::ErrorKind::NotFound);
        let vcs = RevisionVcs {
            file_bytes_at_revision: Box::new(|_, _| Ok(None)),
            ignore_rule_files: Box::new(move |_| Ok(vec![rule.clone()])),
            ..RevisionVcs::default()
        };
        assert!(super::super::try_commit_scope_digest(&vcs, &dir, &Revision("c1".into())).is_err());
    }

    #[test]
    fn commit_scope_digest_of_a_common_dir_differs_from_one_without_its_exclude_file() {
        let dir = temp_dir("commit-scope-common-absent");
        std::fs::write(dir.join("HEAD"), b"ref: refs/heads/main\n").unwrap();
        std::fs::create_dir_all(dir.join("objects")).unwrap();
        let vcs = RevisionVcs {
            tree_entry: Box::new(|_, _| Ok(None)),
            ignore_rule_files: Box::new(|_: &Path| Ok(vec![])),
            ..RevisionVcs::default()
        };
        let absent = commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
        std::fs::create_dir_all(dir.join("info")).unwrap();
        std::fs::write(dir.join("info").join("exclude"), b"gen/\n").unwrap();
        assert_ne!(commit_scope_digest(&vcs, &dir, &Revision("c1".into())), absent);
    }

    #[test]
    fn try_commit_scope_digest_reads_a_common_dir_through_its_commit_tree() {
        const ABSENT: &str = "60463a00081b69a54b78a838c9be278421f18528e15545d3b341cbe1fe5b66bc";
        const EMPTY_IGNORE: &str = "17419642829b18baa611a6aa8d8c5a5bda18a6a3e0abe2118b43a37f6ea03294";
        let dir = temp_dir("commit-scope-common-tree");
        std::fs::write(dir.join("HEAD"), b"ref: refs/heads/main\n").unwrap();
        std::fs::create_dir_all(dir.join("objects")).unwrap();
        #[rustfmt::skip]
        let rows: [(&str, Result<bool, VcsError>, Result<usize, VcsError>, Result<&str, bool>); 6] = [
            ("no scope file in the tree", Ok(false), Err(VcsError::Unavailable), Ok(ABSENT)),
            ("an empty .gitignore in the tree", Ok(true), Ok(1), Ok(EMPTY_IGNORE)),
            ("the tree lookup fails", Err(VcsError::Unavailable), Ok(1), Err(true)),
            ("the stored contents read fails", Ok(true), Err(VcsError::Unavailable), Err(true)),
            ("no stored contents answered for the entry", Ok(true), Ok(0), Err(false)),
            ("two stored contents answered for one entry", Ok(true), Ok(2), Err(false)),
        ];
        for (row, ignore_in_tree, answered, expected) in rows {
            let id = "b".repeat(40);
            let entry = TreeEntry { id: Revision(id.clone()), kind: RevisionEntryKind::File };
            let vcs = RevisionVcs {
                tree_entry: Box::new(move |tree, path| {
                    assert_eq!(tree.0, "c1");
                    let present = ignore_in_tree.clone()?;
                    Ok((present && path == Path::new(".gitignore")).then(|| entry.clone()))
                }),
                stored_contents_up_to: Box::new(move |ids, _| {
                    assert_eq!(ids, std::slice::from_ref(&id));
                    Ok(vec![vec![]; answered.clone()?])
                }),
                ignore_rule_files: Box::new(|_: &Path| Ok(vec![])),
                ..RevisionVcs::default()
            };
            let result = super::super::try_commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
            match expected {
                Ok(digest) => assert_eq!(result.unwrap(), digest, "{row}"),
                Err(true) => assert_eq!(result, Err(VcsError::Unavailable), "{row}"),
                Err(false) => assert!(matches!(result, Err(VcsError::Failed(_))), "{row}: {result:?}"),
            }
        }
    }
}
