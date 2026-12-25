// codechi:test zut
use std::path::Path;

use super::commit_scope_digest::commit_scope_digest;
use super::revision_vcs::RevisionVcs;
use crate::Revision;

const CONFIG: &str = ::source_files::PROJECT_CONFIG_FILENAME;
const IGNORE: &str = ".gitignore";

type Files = &'static [(&'static str, &'static [u8])];

fn commits(first: Files, second: Files) -> RevisionVcs {
    RevisionVcs {
        file_bytes_at_revision: Box::new(move |revision: &Revision, path: &str| {
            let files = if revision.0 == "c1" { first } else { second };
            Ok(files.iter().find(|(name, _)| *name == path).map(|(_, bytes)| bytes.to_vec()))
        }),
        ..RevisionVcs::default()
    }
}

#[test]
fn commit_scope_digest_changes_exactly_when_a_scope_file_at_the_commit_changes() {
    let base: Files = &[(CONFIG, b"{}"), (IGNORE, b"gen.rs\n")];
    #[rustfmt::skip]
    let rows: [(&str, Files, Files, &str, bool); 7] = [
        ("the same scope files at both commits", base, base, "/repo", true),
        ("the same scope files read through another folder: folders are not hashed", base, base, "/elsewhere", true),
        ("the project config file differs at the second commit", base, &[(CONFIG, br#"{"exclude":["gen.rs"]}"#), (IGNORE, b"gen.rs\n")], "/repo", false),
        (".gitignore differs at the second commit", base, &[(CONFIG, b"{}"), (IGNORE, b"other.rs\n")], "/repo", false),
        ("an empty .gitignore at the second commit where the first has none", &[(CONFIG, b"{}")], &[(CONFIG, b"{}"), (IGNORE, b"")], "/repo", false),
        ("the same text in the project config file at one and .gitignore at the other", &[(CONFIG, b"x")], &[(IGNORE, b"x")], "/repo", false),
        ("non-UTF-8 bytes that decode lossily to the same text: raw bytes are hashed", &[(IGNORE, b"\xff")], &[(IGNORE, b"\xfe")], "/repo", false),
    ];
    for (row, first, second, other_dir, equal) in rows {
        let vcs = commits(first, second);
        let before = commit_scope_digest(&vcs, Path::new("/repo"), &Revision("c1".into()));
        let after = commit_scope_digest(&vcs, Path::new(other_dir), &Revision("c2".into()));
        assert_eq!(before == after, equal, "{row}");
    }
}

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
            let vcs = RevisionVcs { ignore_rule_files: Box::new(|_: &Path| Ok(vec![])), ..commits(&[], &[]) };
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
        let vcs = RevisionVcs { ignore_rule_files: Box::new(|_: &Path| Ok(vec![])), ..commits(&[], &[]) };
        let absent = commit_scope_digest(&vcs, &dir, &Revision("c1".into()));
        std::fs::create_dir_all(dir.join("info")).unwrap();
        std::fs::write(dir.join("info").join("exclude"), b"gen/\n").unwrap();
        assert_ne!(commit_scope_digest(&vcs, &dir, &Revision("c1".into())), absent);
    }
}
